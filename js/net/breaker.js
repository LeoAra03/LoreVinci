const state = new Map();

export function key(name) {
  const s = state.get(name) || { fails: 0, openUntil: 0 };
  state.set(name, s);
  return s;
}

export function isOpen(name) {
  const s = key(name);
  return s.openUntil > Date.now();
}

export function fail(name, threshold = 3, cooldownMs = 30000) {
  const s = key(name);
  s.fails += 1;
  if (s.fails >= threshold) { s.openUntil = Date.now() + cooldownMs; s.fails = 0; }
}

export function win(name) {
  const s = key(name);
  s.fails = 0;
  s.openUntil = 0;
}

export function retryAfter(name, ms) {
  key(name).openUntil = Date.now() + ms;
}

export function reset() { state.clear(); }
