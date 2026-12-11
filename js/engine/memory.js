import { store } from '../lib/idb.js';

export const CADENCE = { l1: 6, l2: 18 };

export async function pushL0(runId, msg) {
  const k = `${runId}:${String(Date.now()).padStart(14, '0')}${String(Math.floor(Math.random() * 1000)).padStart(3, '0')}`;
  await store.set('l0', k, { k, runId, ...msg });
  const all = (await store.all('l0')).filter((m) => m.runId === runId).sort((a, b) => a.k.localeCompare(b.k));
  const excess = all.slice(0, Math.max(0, all.length - 10));
  for (const m of excess) await store.del('l0', m.k);
  return all.slice(-10);
}

export async function l0(runId) {
  return (await store.all('l0')).filter((m) => m.runId === runId).sort((a, b) => a.k.localeCompare(b.k));
}

export async function pushL1(runId, digest) {
  const k = `${runId}:${Date.now().toString(36)}`;
  await store.set('l1', k, { k, runId, text: digest, at: Date.now() });
}

export async function l1(runId) {
  return (await store.all('l1')).filter((x) => x.runId === runId).sort((a, b) => a.at - b.at);
}

export async function pushL2(runId, digest) {
  const k = `${runId}:${Date.now().toString(36)}`;
  await store.set('l2', k, { k, runId, text: digest, at: Date.now() });
}

export async function l2(runId) {
  return (await store.all('l2')).filter((x) => x.runId === runId).sort((a, b) => a.at - b.at);
}

export async function pushL3(runId, bullets) {
  const k = `${runId}:${Date.now().toString(36)}`;
  await store.set('l3', k, { k, runId, bullets, at: Date.now() });
}

export async function l3(runId) {
  return (await store.all('l3')).filter((x) => x.runId === runId).sort((a, b) => a.at - b.at);
}

export async function dueL1(runId, turn) {
  return turn > 0 && turn % CADENCE.l1 === 0;
}

export async function dueL2(runId, turn) {
  return turn > 0 && turn % CADENCE.l2 === 0;
}
