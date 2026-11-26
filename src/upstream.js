import config from './config.js';
import log from './logger.js';
import { sleep, backoff } from './util.js';
import keyPool from './keyPool.js';
import { validateKey } from './health.js';
import { breaker } from './engine/circuit.js';

export class UpstreamError extends Error {
  constructor(status, body, retryable) {
    super(`upstream ${status}`);
    this.status = status;
    this.body = body;
    this.retryable = retryable;
  }
}

export function classify(status) {
  if (status === 401 || status === 403) return { kind: 'invalid', retryable: false, swap: true };
  if (status === 402) return { kind: 'balance', retryable: true, swap: true };
  if (status === 429) return { kind: 'rate', retryable: true, swap: config.pool.swapOn429 };
  if (status === 408 || status === 409 || status >= 500) return { kind: 'transient', retryable: true, swap: false };
  return { kind: 'client', retryable: false, swap: false };
}

export async function callUpstream(account, body, signal) {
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

/**
 * Ejecuta la petición con reintento + hot-swap.
 * @returns {Promise<{response: Response, account: object}>}
 */
export async function executeWithContinuity(body) {
  if (breaker.open('upstream')) throw new UpstreamError(503, 'cortacircuitos abierto', false);
  const attempts = config.pool.retryAttempts + 1;

  for (let attempt = 0; attempt < attempts; attempt++) {
    let account = keyPool.active;
    if (!account) {
      account = await keyPool.waitForActive(config.signup.trialPollTimeoutMs);
      if (!account) throw new UpstreamError(503, 'sin credenciales', false);
    }

    const controller = new AbortController();
    const timer = setTimeout(() => controller.abort(), config.upstream.timeoutMs);

    try {
      const response = await callUpstream(account, body, controller.signal);
      clearTimeout(timer);

      if (response.ok) {
        breaker.close('upstream');
        await keyPool.countUse(account.id);
        return { response, account };
      }

      const text = await response.text();
      const verdict = classify(response.status);
      log.warn('upstream', `${response.status} ${verdict.kind} (${attempt + 1}/${attempts})`, text.slice(0, 180));

      if (response.status === 401 || response.status === 403) {
        await keyPool.invalidate(account.id, `http_${response.status}`);
        await keyPool.swap(`http_${response.status}`);
        continue;
      }

      if (verdict.swap) {
        await keyPool.swap(verdict.kind);
        const replacement = await keyPool.waitForActive(config.signup.trialPollTimeoutMs);
        if (replacement) {
          const probe = await validateKey(replacement);
          if (!probe.ok) await keyPool.invalidate(replacement.id, 'probe_failed');
        }
        if (!verdict.retryable) throw new UpstreamError(response.status, text, false);
        continue;
      }

      if (!verdict.retryable) throw new UpstreamError(response.status, text, false);
      await sleep(backoff(attempt, config.pool.retryBaseDelayMs));
    } catch (error) {
      clearTimeout(timer);
      if (error instanceof UpstreamError) throw error;
      if (attempt === attempts - 1) {
        breaker.fail('upstream');
        throw new UpstreamError(error.name === 'AbortError' ? 504 : 502, error.message, false);
      }
      await sleep(backoff(attempt, config.pool.retryBaseDelayMs));
    }
  }

  breaker.fail('upstream');
  throw new UpstreamError(502, 'reintentos agotados', false);
}

/** Llamada silenciosa no-stream (resúmenes, extracciones, validaciones). */
export async function completeSilent(messages, { maxTokens = 800, temperature = 0.3, json = false } = {}) {
  const payload = {
    messages,
    max_tokens: maxTokens,
    temperature,
    stream: false,
  };
  if (json) payload.response_format = { type: 'json_object' };

  const { response } = await executeWithContinuity(payload);
  const data = await response.json();
  return data?.choices?.[0]?.message?.content || '';
}
