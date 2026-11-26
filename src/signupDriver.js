import config from './config.js';
import log from './logger.js';
import { sleep, randomPassword } from './util.js';
import { providerChain, penalize, markDenied } from './mailProviders.js';

class CookieJar {
  #jar = new Map();
  absorb(res) {
    for (const line of res.headers.getSetCookie?.() || []) {
      const [pair] = line.split(';');
      const idx = pair.indexOf('=');
      if (idx > 0) this.#jar.set(pair.slice(0, idx).trim(), pair.slice(idx + 1).trim());
    }
  }
  header() {
    return [...this.#jar].map(([k, v]) => `${k}=${v}`).join('; ');
  }
}

function headers(jar) {
  return {
    'Content-Type': 'application/json',
    'X-Requested-With': 'site',
    Origin: config.signup.baseUrl,
    Referer: `${config.signup.baseUrl}/get-api-key/`,
    'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/130.0 Safari/537.36',
    ...(jar.header() ? { Cookie: jar.header() } : {}),
  };
}

export class SignupError extends Error {
  constructor(code, message) {
    super(message);
    this.code = code;
  }
}

async function account(jar, payload) {
  const res = await fetch(`${config.signup.baseUrl}/api/account`, {
    method: 'POST',
    headers: headers(jar),
    body: JSON.stringify(payload),
    signal: AbortSignal.timeout(45_000),
    redirect: 'manual',
  });
  jar.absorb(res);
  const text = await res.text();
  let body = null;
  try { body = JSON.parse(text); } catch { throw new SignupError('bad_json', text.slice(0, 120)); }
  return { status: res.status, body };
}

async function openLink(jar, url) {
  let target = url;
  for (let hop = 0; hop < 5; hop++) {
    const res = await fetch(target, {
      headers: { ...headers(jar), 'Content-Type': undefined },
      redirect: 'manual',
      signal: AbortSignal.timeout(30_000),
    });
    jar.absorb(res);
    if (res.status >= 300 && res.status < 400) {
      const loc = res.headers.get('location');
      if (!loc) return res.status;
      target = new URL(loc, target).toString();
      continue;
    }
    return res.status;
  }
  return 0;
}

/**
 * Un intento completo con un proveedor concreto.
 * Devuelve la credencial y el estado del crédito (funded | unfunded).
 */
async function attemptWith(provider) {
  const jar = new CookieJar();
  const password = randomPassword(config.signup.passwordLength);
  const inbox = await provider.createInbox();
  const domain = inbox.domain;

  try {
    const signup = await account(jar, { do: 'signup', email: inbox.address, password });
    if (!signup.body?.ok) {
      if (signup.body?.error === 'email_taken') throw new SignupError('email_taken', 'correo ocupado');
      if (signup.body?.error === 'signup_wave') throw new SignupError('signup_wave', 'registro pausado');
      throw new SignupError(signup.body?.error || `http_${signup.status}`, 'registro rechazado');
    }

    const credential = {
      key: signup.body.key,
      baseUrl: signup.body.base_url || config.upstream.baseUrl,
      model: signup.body.model || config.upstream.model,
      email: inbox.address,
      password, // se conserva para /admin/reclaim
    };

    const claim = await account(jar, { do: 'trial_claim' });
    let trialState = claim.body?.trial_state || 'unknown';
    let balance = Number(claim.body?.balance_usd || signup.body?.balance_usd || 0);
    log.info('signup', `${provider.name} → crédito: ${trialState}`);

    if (trialState === 'denied' && balance <= 0) {
      await markDenied(domain);
      return { credential, funded: false, reason: `dominio rechazado: ${domain}` };
    }

    if (trialState === 'mail') {
      const link = await provider.waitForLink(inbox.address, 60);
      if (link) {
        await openLink(jar, link);
        trialState = 'queued';
      }
    }

    const deadline = Date.now() + config.signup.trialPollTimeoutMs;
    while (balance <= 0 && Date.now() < deadline && trialState !== 'denied') {
      await sleep(config.signup.trialPollIntervalMs);
      const me = await account(jar, { do: 'me' });
      balance = Number(me.body?.balance_usd || 0);
      trialState = me.body?.trial_state || trialState;
      if (me.body?.key) credential.key = me.body.key;
    }

    if (trialState === 'denied') await markDenied(domain);
    return { credential, funded: balance > 0, reason: `saldo ${balance}` };
  } finally {
    await provider.deleteInbox(inbox.address).catch(() => {});
  }
}

/**
 * Registro con cadena de proveedores y reintento por dominio.
 * @returns {Promise<{credential:object, funded:boolean}>}
 */
export async function registerAccount() {
  let lastError = new SignupError('none', 'sin proveedores usables');
  const unfunded = [];

  for (let attempt = 0; attempt < config.signup.maxAttempts; attempt++) {
    const chain = providerChain();
    if (!chain.length) {
      throw new SignupError('no_providers', 'ningún proveedor de correo disponible');
    }

    for (const provider of chain) {
      try {
        const result = await attemptWith(provider);
        if (result.funded) return result;

        log.warn('signup', `cuenta sin crédito (${result.reason}); pruebo otro dominio`);
        unfunded.push(result.credential);
        if (unfunded.length >= 3) break;
      } catch (error) {
        lastError = error;
        log.warn('signup', `con ${provider.name}: ${error.message}`);
        penalize(provider.name, error);
        if (error.code === 'signup_wave') {
          await sleep(30_000);
          break;
        }
      }
    }

    if (unfunded.length >= 3) break;
    await sleep(1500);
  }

  if (unfunded.length) {
    return { credential: unfunded[0], funded: false };
  }
  throw lastError;
}

/** Reintenta el crédito en una cuenta ya creada (por si se libera más tarde). */
export async function reclaimTrial(credential) {
  const jar = new CookieJar();
  const login = await account(jar, {
    do: 'login',
    email: credential.email,
    password: credential.password,
  });
  if (!login.body?.ok) throw new SignupError('login_failed', 'no se pudo entrar');

  await account(jar, { do: 'trial_claim' });
  const me = await account(jar, { do: 'me' });
  const balance = Number(me.body?.balance_usd || 0);
  return { funded: balance > 0, trialState: me.body?.trial_state || 'unknown', balance };
}
