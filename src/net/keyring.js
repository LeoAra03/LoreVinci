// src/net/keyring.js
const DAY = 86_400_000;
export class Keyring {
  #db = JSON.parse(localStorage.getItem('lv.keys.v1') || '{}');

  #roll(lane) {
    const e = (this.#db[lane.id] ??= { day: 0, used: 0, keys: [] });
    const today = Math.floor(Date.now() / DAY);
    if (e.day !== today) { e.day = today; e.used = 0; for (const k of e.keys) k.used = 0; }
    return e;
  }
  has(lane) { return !lane.needsKey || this.#roll(lane).keys.some((k) => !k.dead && this.#room(lane, k)); }
  #room(lane, k) { const b = lane.budget ?? {}; return (k.used ?? 0) < (b.day ?? Infinity); }
  take(lane) {
    if (!lane.needsKey) return [null];
    const e = this.#roll(lane);
    const keys = e.keys.filter((k) => !k.dead && this.#room(lane, k));
    if (!keys.length) return [];
    keys.sort((a, b) => (a.used ?? 0) - (b.used ?? 0));
    return keys.slice(0, 2).map((k) => { k.used = (k.used ?? 0) + 1; return k; });
  }
  kill(lane, k) { if (!k) return; k.dead = true; this.save(); }
  add(lane, value, model) { this.#roll(lane).keys.push({ value, model, used: 0 }); this.save(); }
  save() { localStorage.setItem('lv.keys.v1', JSON.stringify(this.#db)); }
}
export const keyring = new Keyring();
