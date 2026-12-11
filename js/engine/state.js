import { store } from '../lib/idb.js';

export async function loadRun(runId) {
  return store.get('run', runId);
}

export async function saveRun(run) {
  await store.set('run', run.id, run);
  return run;
}

export async function patchRun(runId, patch) {
  const run = await loadRun(runId);
  if (!run) throw new Error('partida no encontrada');
  Object.assign(run, patch);
  await saveRun(run);
  return run;
}

export function assertAlive(run) {
  if (!run) throw new Error('partida no encontrada');
  if (run.closed) throw new Error('partida cerrada');
  return run;
}
