const DB = 'lorevinci';
const VER = 1;
export const STORES = ['run', 'canon', 'l0', 'l1', 'l2', 'l3', 'npc', 'clock', 'meta', 'seed', 'export', 'keyring', 'book'];

let dbp = null;

export function open() {
  if (dbp) return dbp;
  dbp = new Promise((res, rej) => {
    const r = indexedDB.open(DB, VER);
    r.onupgradeneeded = () => {
      const db = r.result;
      for (const s of STORES) if (!db.objectStoreNames.contains(s)) db.createObjectStore(s, { keyPath: 'k' });
    };
    r.onsuccess = () => res(r.result);
    r.onerror = () => rej(r.error);
  });
  return dbp;
}

async function tx(store, mode) {
  const db = await open();
  return db.transaction(store, mode).objectStore(store);
}

// Degradado a memoria de sesión cuando IndexedDB no está disponible
// (entornos sin IDB, cuota agotada, pruebas): mismos datos, misma API.
const mem = new Map();
const memStore = (s) => ({
  name: s,
  async get(k) { return mem.get(`${s}:${k}`)?.v; },
  async set(k, v) { mem.set(`${s}:${k}`, { k, v }); },
  async del(k) { mem.delete(`${s}:${k}`); },
  async all() {
    const out = [];
    for (const [mk, v] of mem) if (mk.startsWith(`${s}:`)) out.push(v.v);
    return out;
  },
  async clear() {
    for (const mk of [...mem.keys()]) if (mk.startsWith(`${s}:`)) mem.delete(mk);
  }
});

const hasIDB = () => typeof indexedDB !== 'undefined';

export const store = {
  async get(s, k) {
    if (!hasIDB()) return memStore(s).get(k);
    const o = await tx(s, 'readonly'); return (await new Promise((r, j) => { const q = o.get(k); q.onsuccess = () => r(q.result); q.onerror = () => j(q.error); }))?.v;
  },
  async set(s, k, v) {
    if (!hasIDB()) return memStore(s).set(k, v);
    const o = await tx(s, 'readwrite'); return new Promise((r, j) => { const q = o.put({ k, v }); q.onsuccess = () => r(); q.onerror = () => j(q.error); });
  },
  async del(s, k) {
    if (!hasIDB()) return memStore(s).del(k);
    const o = await tx(s, 'readwrite'); return new Promise((r, j) => { const q = o.delete(k); q.onsuccess = () => r(); q.onerror = () => j(q.error); });
  },
  async all(s) {
    if (!hasIDB()) return memStore(s).all();
    const o = await tx(s, 'readonly'); return new Promise((r, j) => { const q = o.getAll(); q.onsuccess = () => r(q.result.map((x) => x.v)); q.onerror = () => j(q.error); });
  },
  async clear(s) {
    if (!hasIDB()) return memStore(s).clear();
    const o = await tx(s, 'readwrite'); return new Promise((r, j) => { const q = o.clear(); q.onsuccess = () => r(); q.onerror = () => j(q.error); });
  }
};
