import { store } from '../lib/idb.js';

export async function add(runId, fact, weight = 1) {
  const k = `${runId}:${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}`;
  await store.set('canon', k, { id: k, runId, fact: String(fact).trim(), weight, at: Date.now() });
  return k;
}

export async function list(runId, limit = 40) {
  const all = await store.all('canon');
  return all.filter((c) => c.runId === runId).sort((a, b) => b.weight - a.weight || a.at - b.at).slice(0, limit);
}

export async function dead(runId) {
  return (await list(runId, 200)).filter((c) => /^muerte:/i.test(c.fact));
}

export async function debts(runId) {
  return (await list(runId, 200)).filter((c) => /^deuda:/i.test(c.fact));
}

export function render(rows) {
  return rows.map((c) => `- ${c.fact}`).join('\n');
}
