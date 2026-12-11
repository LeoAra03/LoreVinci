import * as engine from './engine.js';

const HANDLERS = {
  boot: engine.boot,
  turn: engine.turn
};

self.onmessage = async ({ data }) => {
  const { req, type, payload } = data;
  const fn = HANDLERS[type];
  if (!fn) return self.postMessage({ req, err: `sin handler: ${type}` });
  try {
    const out = await fn(payload, (ev) => self.postMessage({ ev }));
    self.postMessage({ req, out });
  } catch (e) {
    self.postMessage({ req, err: String(e?.message || e) });
  }
};
