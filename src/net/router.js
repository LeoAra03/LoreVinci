// src/net/router.js
import { LANES } from './lanes.js';
import { breaker } from './breaker.js';
import { keyring } from './keyring.js';
import { adapterFor } from './adapters/index.js';
import { estimate } from '../engine/tokens.js';

const W = { prose:{q:3,f:3,v:1}, json:{q:1,f:1,v:4}, quick:{q:1,f:1,v:5}, image:{q:2,f:2,v:2} };

const score = (l, task) => {
  const w = W[task] ?? W.prose;
  let s = l.q * w.q + l.f * w.f + l.v * w.v;
  if (breaker.failures(l.id) > 0) s -= 6 * breaker.failures(l.id);
  if (!keyring.has(l)) s -= 25;
  if (breaker.cooled(l.id)) s -= 40;
  return s;
};

export function rank(task) {
  return LANES.filter((l) => l.tasks.includes(task))
    .map((l) => ({ l, s: score(l, task) }))
    .sort((a, b) => b.s - a.s)
    .map((x) => x.l);
}

export async function stream(task, messages, { onToken, signal, budget }) {
  let lastErr = null;
  for (const lane of rank(task)) {
    if (breaker.cooled(lane.id)) continue;
    for (const key of keyring.take(lane)) {
      let out = '';
      let msgs = messages;
      try {
        const it = adapterFor(lane).chat({ messages: msgs, model: key?.model || lane.model, key: key?.value, signal });
        for await (const d of it) { out += d; onToken(d); }
        breaker.ok(lane.id);
        return { lane: lane.id, text: out };
      } catch (err) {
        lastErr = err;
        const st = err.status ?? 0;
        if (st === 401 || st === 402) keyring.kill(lane, key);
        if (st === 413) {
          budget = Math.floor(budget * 0.6);
          msgs = messages.slice(-Math.max(2, Math.floor(messages.length * 0.6)));
        }
        breaker.fail(lane.id, st);
        if (out.length > 80 && task === 'prose') {
          // handoff: no se pierde lo ya narrado
          messages = [...messages,
            { role: 'assistant', content: out },
            { role: 'user', content: 'Continúa exactamente desde el corte, sin repetir ni resumir.' }];
        }
      }
    }
  }
  throw lastErr ?? new Error('sin carriles');
}

export const budgetFor = (task, turn) =>
  task === 'json' ? 900 : Math.min(7000, 2600 + turn * 12) + (estimate.length(0));
