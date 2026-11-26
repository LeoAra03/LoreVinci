/** PRNG determinista por semilla: mismo estado → mismo resultado. */
export function mulberry32(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export function hashSeed(...parts) {
  let h = 2166136261;
  for (const part of parts.join('|')) {
    h ^= part.charCodeAt(0);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

export function rngFor(sessionId, turn, salt = '') {
  return mulberry32(hashSeed(sessionId, String(turn), salt));
}

export const roll100 = (rng) => 1 + Math.floor(rng() * 100);
export const pick = (rng, list) => list[Math.floor(rng() * list.length)];
export const chance = (rng, pct) => rng() * 100 < pct;
