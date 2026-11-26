import config from './config.js';
import log from './logger.js';

/**
 * Validación mínima de una credencial: una petición de 1 token.
 * @returns {Promise<{ok:boolean, status:number, detail:string}>}
 */
export async function validateKey(credential) {
  const started = Date.now();
  try {
    const res = await fetch(`${credential.baseUrl}/chat/completions`, {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${credential.key}`,
        'Content-Type': 'application/json',
      },
      body: JSON.stringify({
        model: credential.model,
        messages: [{ role: 'user', content: 'ping' }],
        max_tokens: 1,
        stream: false,
      }),
      signal: AbortSignal.timeout(30_000),
    });
    const text = await res.text();
    const ms = Date.now() - started;
    if (res.ok) {
      log.ok('health', `clave válida en ${ms}ms`);
      return { ok: true, status: res.status, detail: `ok ${ms}ms` };
    }
    if (res.status === 402) {
      log.warn('health', 'clave válida pero sin crédito');
      return { ok: false, status: 402, detail: 'no_credit' };
    }
    log.warn('health', `clave rechazada (${res.status})`, text.slice(0, 160));
    return { ok: false, status: res.status, detail: text.slice(0, 300) };
  } catch (error) {
    log.warn('health', `validación falló: ${error.message}`);
    return { ok: false, status: 0, detail: error.message };
  }
}

export function sameModel(credential) {
  return credential.model || config.upstream.model;
}
