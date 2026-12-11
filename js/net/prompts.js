const cache = new Map();

export async function readPrompt(path) {
  if (cache.has(path)) return cache.get(path);
  const r = await fetch(`/prompts/${path}`);
  if (!r.ok) throw new Error(`prompt ${path}`);
  const t = await r.text();
  cache.set(path, t);
  return t;
}
