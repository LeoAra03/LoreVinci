import fs from 'node:fs/promises';
import path from 'node:path';
import config from './config.js';
import log from './logger.js';
import { tailByChars } from './util.js';

const CACHE_FILE = path.join(config.dataDir, 'work-cache.json');
const TTL = 7 * 24 * 3600_000;
const cache = new Map();

async function loadCache() {
  try {
    const raw = JSON.parse(await fs.readFile(CACHE_FILE, 'utf8'));
    for (const [k, v] of Object.entries(raw)) cache.set(k, v);
  } catch {
    /* sin caché */
  }
}

async function saveCache() {
  await fs.mkdir(config.dataDir, { recursive: true }).catch(() => {});
  await fs.writeFile(CACHE_FILE, JSON.stringify(Object.fromEntries(cache)), { mode: 0o600 }).catch(() => {});
}

let loaded = false;

/** Ficha canónica desde Jikan (sin clave). Cache 7 días. */
export async function workSheet(title) {
  if (!loaded) {
    loaded = true;
    await loadCache();
  }
  const key = title.toLowerCase();
  const hit = cache.get(key);
  if (hit && Date.now() - hit.at < TTL) return hit.text;

  try {
    const res = await fetch(
      `https://api.jikan.moe/v4/anime?q=${encodeURIComponent(title)}&limit=1`,
      { signal: AbortSignal.timeout(12_000) },
    );
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data = await res.json();
    const item = data?.data?.[0];
    if (!item) throw new Error('sin resultados');

    const text = tailByChars(
      [
        `${item.title} (${item.year || 's/f'})`,
        `Géneros: ${[...(item.genres || []), ...(item.themes || [])].map((g) => g.name).join(', ') || 'n/d'}`,
        item.synopsis || '',
      ].filter(Boolean).join('\n'),
      700,
    );

    cache.set(key, { at: Date.now(), text });
    saveCache();
    log.debug('web', `ficha obtenida: ${title}`);
    return text;
  } catch (error) {
    log.debug('web', `sin ficha para ${title}: ${error.message}`);
    return '';
  }
}
