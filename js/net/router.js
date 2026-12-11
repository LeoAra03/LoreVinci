import { ranked } from './adapters/index.js';
import * as breaker from './breaker.js';
import { snapshot, resumePrompt, merge } from './continuity.js';

const GAP_POLLINATIONS = 45000;
let lastPollinations = 0;

export async function route(task, msgs, { onToken } = {}) {
  const lanes = ranked(task);
  let partial = '';
  let lastErr = null;

  for (const lane of lanes) {
    if (lane.name === 'template') break;
    if (breaker.isOpen(lane.name)) continue;

    if (lane.name === 'pollinations' && Date.now() - lastPollinations < GAP_POLLINATIONS) continue;

    try {
      // Handoff: el contexto base se conserva; el corte se retoma como instrucción nueva.
      const send = partial
        ? [...msgs, { role: 'user', content: resumePrompt(partial) }]
        : msgs;

      const out = await lane.fn.chat(send, {
        onToken: (tk) => { partial += tk; onToken?.(tk); }
      });

      breaker.win(lane.name);
      return partial ? merge(partial, out.replace(partial, '')) : out;
    } catch (e) {
      lastErr = e;
      const msg = String(e.message || e);
      if (msg === '401' || msg === '403') { breaker.fail(lane.name, 1, 3600e3); continue; }
      if (msg === '429') { breaker.retryAfter(lane.name, 30000); continue; }
      breaker.fail(lane.name);
      partial = partial || snapshot(partial);
    }
  }

  if (partial) return partial;
  throw lastErr || new Error('sin carriles');
}

export { GAP_POLLINATIONS };
