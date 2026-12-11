import { store } from '../lib/idb.js';
import { saveSoon } from '../lib/debounce.js';

let cache = null;

export async function load() {
  if (cache) return cache;
  cache = (await store.get('keyring', 'main')) || { keys: [], day: dayKey(), used: {} };
  if (cache.day !== dayKey()) { cache.day = dayKey(); cache.used = {}; }
  return cache;
}

function dayKey() { return new Date().toISOString().slice(0, 10); }

export async function add({ provider, key, budget = 200, visibility = 'secret' }) {
  const kr = await load();
  kr.keys.push({ id: `${provider}:${key.slice(-6)}`, provider, key, budget, visibility, dead: false });
  await store.set('keyring', 'main', kr); // persistencia inmediata: una clave no se puede perder
  return kr;
}

export async function pick(provider) {
  const kr = await load();
  const pool = kr.keys.filter((k) => k.provider === provider && !k.dead && (kr.used[k.id] || 0) < k.budget);
  if (!pool.length) return null;
  pool.sort((a, b) => (kr.used[a.id] || 0) - (kr.used[b.id] || 0));
  return pool[0];
}

export async function spend(id) {
  const kr = await load();
  kr.used[id] = (kr.used[id] || 0) + 1;
  persist();
}

export async function kill(id) {
  const kr = await load();
  const k = kr.keys.find((x) => x.id === id);
  if (k) k.dead = true;
  persist();
}

export async function stats() {
  const kr = await load();
  return kr.keys.map((k) => ({ id: k.id, provider: k.provider, dead: k.dead, used: kr.used[k.id] || 0, budget: k.budget }));
}

function persist() {
  saveSoon(store, 'keyring', 'main', cache);
}

export function _reset() { cache = null; }
