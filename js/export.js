import { store, STORES } from './lib/idb.js';
import { signPayload } from './lib/hash.js';

export async function exportRun(runId) {
  const payload = { runId, at: Date.now(), data: {} };
  for (const s of STORES) {
    if (s === 'keyring') continue;
    const rows = await store.all(s);
    payload.data[s] = rows.filter((r) => !r.runId || r.runId === runId);
  }
  return signPayload(payload);
}

export async function importRun(env) {
  const { verifyPayload } = await import('./lib/hash.js');
  if (!(await verifyPayload(env))) throw new Error('firma inválida');
  const { data } = env.payload;
  for (const [s, rows] of Object.entries(data)) {
    for (const r of rows) await store.set(s, r.id || r.k || `${s}-${Math.random()}`, r);
  }
  return true;
}
