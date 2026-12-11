import { store } from '../lib/idb.js';

const DEFAULT = [
  { k: 'asedio', n: 0, max: 6, label: 'Asedio' },
  { k: 'rumor', n: 0, max: 4, label: 'Rumor' },
  { k: 'marea', n: 0, max: 8, label: 'Marea' }
];

export async function ensure(runId) {
  const got = await store.get('clock', runId);
  if (got) return got;
  const c = DEFAULT.map((x) => ({ ...x, runId }));
  await store.set('clock', runId, c);
  return c;
}

export async function advance(runId, key, by = 1) {
  const list = await ensure(runId);
  const c = list.find((x) => x.k === key);
  if (!c) return list;
  c.n = Math.min(c.max, c.n + by);
  await store.set('clock', runId, list);
  return list;
}

export function render(list) {
  return list.map((c) => `${c.label}: ${'▮'.repeat(c.n)}${'▯'.repeat(c.max - c.n)}`).join(' · ');
}
