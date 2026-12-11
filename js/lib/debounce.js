export function debounce(fn, ms = 250) {
  let t = 0;
  return function (...args) {
    clearTimeout(t);
    t = setTimeout(() => fn.apply(this, args), ms);
  };
}

const pending = new Map();

export function saveSoon(store, key, value, ms = 400) {
  const id = `${store?.name ?? 's'}:${key}`;
  clearTimeout(pending.get(id));
  pending.set(id, setTimeout(() => {
    pending.delete(id);
    Promise.resolve(store.set(key, value)).catch(() => {});
  }, ms));
}
