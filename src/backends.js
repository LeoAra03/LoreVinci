import log from './logger.js';

const COOLDOWN = 5 * 60_000;
const state = new Map();

export const backends = [
  { id: 'uncensored', lane: 'pool', model: 'uncensored', minGap: 300, priority: 1 },
  {
    id: 'pollinations',
    lane: 'http',
    url: 'https://text.pollinations.ai/openai?referrer=lorevinci',
    model: 'openai',
    minGap: 1500,
    priority: 2,
  },
  {
    id: 'airforce',
    lane: 'http',
    url: 'https://api.airforce/v1/chat/completions',
    model: 'gpt-4o-mini',
    minGap: 2500,
    priority: 3,
  },
  {
    id: 'pollinations-fast',
    lane: 'http',
    url: 'https://text.pollinations.ai/openai?referrer=lorevinci',
    model: 'openai-fast',
    minGap: 1500,
    priority: 4,
  },
].sort((a, b) => a.priority - b.priority);

const lastCall = new Map();

function entry(id) {
  if (!state.has(id)) state.set(id, { until: 0, failures: 0 });
  return state.get(id);
}

export function cooled(id) {
  return entry(id).until > Date.now();
}

export function demote(id, ms = COOLDOWN) {
  const e = entry(id);
  e.failures += 1;
  e.until = Date.now() + ms * Math.min(4, e.failures);
  log.warn('backend', `${id} degradado ${Math.round(ms * Math.min(4, e.failures) / 1000)}s`);
}

export function promote(id) {
  const e = entry(id);
  e.failures = 0;
  e.until = 0;
}

export function gapOk(id) {
  const backend = backends.find((b) => b.id === id);
  return Date.now() - (lastCall.get(id) || 0) >= (backend?.minGap || 0);
}

export function markCall(id) {
  lastCall.set(id, Date.now());
}

/** Comprueba que el backend responde de verdad. */
export async function probe(backend) {
  if (backend.lane === 'pool') {
    const keyPool = (await import('./keyPool.js')).default;
    const ok = keyPool.hasActive();
    return ok;
  }
  try {
    const res = await fetch(backend.url, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/130.0 Safari/537.36',
        Origin: 'https://lorevinci.local',
      },
      body: JSON.stringify({
        model: backend.model,
        messages: [{ role: 'user', content: 'ping' }],
        max_tokens: 1,
        stream: false,
      }),
      signal: AbortSignal.timeout(12_000),
    });
    if (res.ok) {
      promote(backend.id);
      return true;
    }
    log.debug('backend', `${backend.id} probe ${res.status}`);
    return false;
  } catch {
    return false;
  }
}

/** Sondea todos en paralelo y devuelve el primero usable. */
export async function warm() {
  const results = await Promise.allSettled(
    backends.map(async (b) => ({ id: b.id, ok: await probe(b) })),
  );
  const usable = results
    .filter((r) => r.status === 'fulfilled' && r.value.ok)
    .map((r) => r.value.id);

  for (const backend of backends) {
    if (!usable.includes(backend.id)) demote(backend.id, 60_000);
  }
  log.info('backend', `disponibles: ${usable.join(', ') || 'ninguno'}`);
  return usable;
}

export function current() {
  return backends.find((b) => !cooled(b.id)) || null;
}

export function status() {
  return backends.map((b) => ({
    id: b.id,
    cooled: cooled(b.id),
    failures: entry(b.id).failures,
  }));
}

export const order = () =>
  process.env.BACKENDS
    ? process.env.BACKENDS.split(',').map((id) => backends.find((b) => b.id === id.trim())).filter(Boolean)
    : backends;
