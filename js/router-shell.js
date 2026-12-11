import { store } from './lib/idb.js';
import { sha256 } from './lib/hash.js';
import * as canon from './engine/canon.js';

const WORKER_URL = '/js/engine/worker.js';
let worker = null;
let seq = 0;
let currentRunId = null;
const pending = new Map();
const listeners = new Set();

function ensure() {
  if (worker) return worker;
  worker = new Worker(WORKER_URL, { type: 'module' });
  worker.onmessage = ({ data }) => {
    if (data.req && pending.has(data.req)) {
      const { res, rej } = pending.get(data.req);
      pending.delete(data.req);
      data.err ? rej(new Error(data.err)) : res(data.out);
    }
    if (data.ev) for (const fn of listeners) fn(data.ev);
  };
  return worker;
}

function call(type, payload = {}) {
  const req = ++seq;
  return new Promise((res, rej) => {
    pending.set(req, { res, rej });
    ensure().postMessage({ req, type, payload });
    setTimeout(() => {
      if (pending.has(req)) { pending.delete(req); rej(new Error('timeout')); }
    }, 120000);
  });
}

export function onEvent(fn) { listeners.add(fn); }

export async function openRun(workId) {
  let run = (await store.all('run')).find((r) => r.workId === workId && !r.closed);
  if (run) { currentRunId = run.id; return run; }
  const seed = await (await fetch(`/seeds/${workId}/0.json`)).json();
  run = {
    id: `${workId}-${Date.now().toString(36)}`,
    workId,
    turn: 0,
    fails: 0,
    streak: 0,
    deaths: 0,
    lethality: seed.lethality ?? 3,
    name: '',
    seedScene: seed.scene,
    comp: seed.comp ?? 0,
    mood: seed.mood ?? 'calma',
    cast: seed.cast || [],
    createdAt: Date.now(),
    closed: false
  };

  // Herencia de campaña: el canon sobrevive y el mundo recuerda al muerto.
  const prevs = (await store.all('run')).filter((r) => r.workId === workId && r.closed);
  const prev = prevs.sort((a, b) => (b.createdAt || 0) - (a.createdAt || 0))[0];
  if (prev) {
    run.lethality = prev.lethality ?? run.lethality;
    run.lineage = (prev.lineage || []).concat(prev.name || 'sin nombre');
    const inherited = (await store.all('canon')).filter((c) => c.runId === prev.id && /^(muerte|deuda):/i.test(c.fact));
    for (const c of inherited) await canon.add(run.id, c.fact, c.weight ?? 2);
  }

  await store.set('run', run.id, run);
  currentRunId = run.id;
  await call('boot', { run });
  return run;
}

export async function send(msg) {
  const runs = await store.all('run');
  const run = runs.find((r) => r.id === currentRunId && !r.closed)
    || runs.find((r) => !r.closed);
  if (!run) return;
  currentRunId = run.id;
  return call('turn', { runId: run.id, ...msg });
}

export async function resume() {
  const run = (await store.all('run')).find((r) => !r.closed);
  if (!run) return null;
  currentRunId = run.id;
  await call('boot', { run });
  return run;
}

export { call, sha256 };
