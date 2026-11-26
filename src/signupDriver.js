import config from './config.js';
import log from './logger.js';
import { sleep, randomPassword } from './util.js';
import { getMailProvider, getMailChain } from './mailProviders.js';

/**
 * Cookie jar mínimo (el registro usa sesión por cookie).
 */
class CookieJar {
  #jar = new Map();

  absorb(res) {
    const raw = res.headers.getSetCookie?.() || [];
    for (const line of raw) {
      const [pair] = line.split(';');
      const idx = pair.indexOf('=');
      if (idx > 0) this.#jar.set(pair.slice(0, idx).trim(), pair.slice(idx + 1).trim());
    }
  }

  header() {
    return [...this.#jar].map(([k, v]) => `${k}=${v}`).join('; ');
  }
}

function browserHeaders(jar) {
  return {
    'Content-Type': 'application/json',
    'X-Requested-With': 'site',
    Origin: config.signup.baseUrl,
    Referer: `${config.signup.baseUrl}/get-api-key/`,
    'User-Agent':
      'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36',
    ...(jar.header() ? { Cookie: jar.header() } : {}),
  };
}

export class SignupError extends Error {
  constructor(code, message) {
    super(message);
    this.code = code;
  }
}

async function accountCall(jar, payload) {
  const res = await fetch(`${config.signup.baseUrl}/api/account`, {
    method: 'POST',
    headers: browserHeaders(jar),
    body: JSON.stringify(payload),
    signal: AbortSignal.timeout(45_000),
    redirect: 'manual',
  });
  jar.absorb(res);
  const text = await res.text();
  let body;
  try {
    body = JSON.parse(text);
  } catch {
    throw new SignupError('bad_json', `respuesta no JSON (${res.status}): ${text.slice(0, 160)}`);
  }
  return { status: res.status, body };
}

async function openLink(jar, url) {
  let target = url;
  for (let hop = 0; hop < 5; hop++) {
    const res = await fetch(target, {
      headers: { ...browserHeaders(jar), 'Content-Type': undefined },
      redirect: 'manual',
      signal: AbortSignal.timeout(30_000),
    });
    jar.absorb(res);
    if (res.status >= 300 && res.status < 400) {
      const location = res.headers.get('location');
      if (!location) return res.status;
      target = new URL(location, target).toString();
      continue;
    }
    return res.status;
  }
  return 0;
}

/**
 * Crea una cuenta, reclama el crédito de prueba y devuelve la credencial.
 * Prueba la cadena de proveedores de correo en orden.
 * @returns {Promise<{key:string, baseUrl:string, model:string, email:string, provider:string}>}
 */
export async function registerAccount({ mailProviderName } = {}) {
  const chain = mailProviderName ? [getMailProvider(mailProviderName)] : getMailChain();
  let lastError = null;
  for (const provider of chain) {
    try {
      return await registerWithProvider(provider);
    } catch (error) {
      lastError = error;
      // La ola de registro no depende del correo: no tiene sentido probar otro.
      if (error?.code === 'signup_wave') throw error;
      log.warn('signup', `con ${provider.name}: ${error.message}`);
    }
  }
  throw lastError || new SignupError('no_provider', 'ningún proveedor de correo disponible');
}

async function registerWithProvider(provider) {
  const jar = new CookieJar();
  const password = randomPassword(config.signup.passwordLength);

  const inbox = await provider.createInbox();
  log.info('signup', `buzón creado vía ${provider.name}`, inbox.address);

  const signupAt = Date.now();
  const { status, body } = await accountCall(jar, {
    do: 'signup',
    email: inbox.address,
    password,
  });

  if (!body?.ok) {
    if (body?.error === 'email_taken') throw new SignupError('email_taken', 'correo ya registrado');
    if (body?.error === 'signup_wave') throw new SignupError('signup_wave', 'registro por correo pausado');
    throw new SignupError(body?.error || `http_${status}`, `registro falló: ${JSON.stringify(body).slice(0, 200)}`);
  }

  let credential = {
    key: body.key,
    baseUrl: body.base_url || config.upstream.baseUrl,
    model: body.model || config.upstream.model,
    email: inbox.address,
    provider: provider.name,
  };

  // El crédito de prueba puede requerir confirmación por correo.
  const claim = await accountCall(jar, { do: 'trial_claim' });
  let trialState = claim.body?.trial_state || 'unknown';
  log.info('signup', `estado de crédito: ${trialState}`);

  if (trialState === 'mail') {
    log.info('signup', 'esperando correo de confirmación…');
    const found = await provider.waitForVerificationLink(inbox.address, {
      since: signupAt,
      waitSeconds: 60,
    });
    if (found?.link) {
      const code = await openLink(jar, found.link);
      log.info('signup', `enlace de confirmación abierto (${code})`);
      trialState = 'queued';
    } else {
      log.warn('signup', 'sin correo de confirmación; sigo con el saldo actual');
    }
  }

  // Sondeo hasta que el crédito aparezca (o se agote el plazo).
  const deadline = Date.now() + config.signup.trialPollTimeoutMs;
  let balance = Number(body.balance_usd || 0);
  while (balance <= 0 && Date.now() < deadline) {
    await sleep(config.signup.trialPollIntervalMs);
    const me = await accountCall(jar, { do: 'me' });
    balance = Number(me.body?.balance_usd || 0);
    trialState = me.body?.trial_state || trialState;
    if (me.body?.key) credential.key = me.body.key;
    log.debug('signup', `saldo ${balance} · estado ${trialState}`);
    if (trialState === 'denied') break;
  }

  if (balance <= 0) {
    log.warn('signup', 'la cuenta quedó sin saldo tras el registro', inbox.address);
  }

  if (!credential.key) throw new SignupError('no_key', 'el registro no devolvió API key');

  await provider.deleteInbox(inbox.address).catch(() => {});

  return { ...credential, balanceUsd: balance, passwordHint: password.length };
}
