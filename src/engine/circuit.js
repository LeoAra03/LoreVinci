import log from '../logger.js';

const LIMIT = 4;
const COOLDOWN = 60_000;

const state = new Map();

/** Cortacircuitos simple: evita que un fallo en cadena tumbe la app. */
export const breaker = {
  open(name) {
    const entry = state.get(name);
    return Boolean(entry && entry.until > Date.now());
  },
  fail(name) {
    const entry = state.get(name) || { count: 0, until: 0 };
    entry.count += 1;
    if (entry.count >= LIMIT) {
      entry.until = Date.now() + COOLDOWN;
      entry.count = 0;
      log.warn('breaker', `${name} abierto ${COOLDOWN / 1000}s`);
    }
    state.set(name, entry);
  },
  close(name) {
    state.delete(name);
  },
};
