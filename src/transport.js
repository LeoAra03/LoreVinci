import config from './config.js';
import log from './logger.js';
import keyPool from './keyPool.js';
import { validateKey } from './health.js';
import { sleep, backoff } from './util.js';
import { breaker } from './engine/circuit.js';
import { current, demote, promote, gapOk, markCall, order, cooled } from './backends.js';

export class TransportError extends Error {
  constructor(status, body) {
    super(`transport ${status}`);
    this.status = status;
    this.body = body;
  }
}

const UA = 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/130.0 Safari/537.36';

async function keyless(backend, body, signal) {
  return fetch(backend.url, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      Accept: body.stream ? 'text/event-stream' : 'application/json',
      'User-Agent': UA,
      Origin: 'https://lorevinci.local',
      Referer: 'https://lorevinci.local/',
    },
    body: JSON.stringify({ ...body, model: backend.model }),
    signal,
  });
}

async function pooled(account, body, signal) {
  return fetch(`${account.baseUrl}/chat/completions`, {
    method: 'POST',
    headers: {
      Authorization: `Bearer ${account.key}`,
      'Content-Type': 'application/json',
      Accept: body.stream ? 'text/event-stream' : 'application/json',
    },
    body: JSON.stringify({ ...body, model: account.model || config.upstream.model }),
    signal,
  });
}

async function attempt(backend, body, signal) {
  if (backend.lane === 'pool') {
    const account = keyPool.active || (await keyPool.waitForActive(20_000));
    if (!account) throw new TransportError(503, 'sin cuenta');
    return { response: await pooled(account, body, signal), account };
  }
  return { response: await keyless(backend, body, signal), account: null };
}

/**
 * Ejecuta contra la primera vía sana, con degradación y reintento.
 * Nunca lanza si queda cualquier backend vivo.
 */
export async function execute(body) {
  const lanes = order();
  let last = new TransportError(503, 'sin backends');

  for (let round = 0; round < 2; round++) {
    for (const backend of lanes) {
      if (cooled(backend.id)) continue;

      if (!gapOk(backend.id)) {
        await sleep(Math.min(2500, backend.minGap));
      }
      markCall(backend.id);

      const controller = new AbortController();
      const timer = setTimeout(() => controller.abort(), config.upstream.timeoutMs);

      try {
        const { response, account } = await attempt(backend, body, controller.signal);
        clearTimeout(timer);

        if (response.ok) {
          promote(backend.id);
          if (account) await keyPool.countUse(account.id);
          response.lane = backend.id;
          return response;
        }

        const text = await response.text();
        log.warn('transport', `${backend.id} ${response.status}`, text.slice(0, 140));

        if (response.status === 402 || response.status === 401) {
          if (account) {
            await keyPool.invalidate(account.id, `http_${response.status}`);
            await keyPool.swap(`http_${response.status}`);
          }
          demote(backend.id, 60_000);
          continue;
        }

        if (response.status === 429 || response.status >= 500) {
          demote(backend.id);
          continue;
        }

        last = new TransportError(response.status, text);
      } catch (error) {
        clearTimeout(timer);
        last = new TransportError(error.name === 'AbortError' ? 504 : 502, error.message);
        log.warn('transport', `${backend.id}: ${error.message}`);
        demote(backend.id, 30_000);
      }
    }

    if (round === 0) {
      const warm = await import('./backends.js');
      await warm.warm();
      await sleep(400);
    }
  }

  breaker.fail('transport');
  throw last;
}

/** Llamada silenciosa (resumen, extracción, validaciones). */
export async function completeSilent(messages, { maxTokens = 600, temperature = 0.3, json = false } = {}) {
  const payload = { messages, max_tokens: maxTokens, temperature, stream: false };
  if (json) payload.response_format = { type: 'json_object' };

  const response = await execute(payload);
  const data = await response.json();
  return data?.choices?.[0]?.message?.content || '';
}
