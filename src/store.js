import fs from 'node:fs/promises';
import path from 'node:path';
import config from './config.js';
import { writeJsonAtomic, readJson } from './util.js';

const SESSIONS_DIR = path.join(config.dataDir, 'sessions');
const LOGS_DIR = path.join(config.dataDir, 'logs');
const POOL_FILE = path.join(config.dataDir, 'pool.json');

export async function ensureDirs() {
  await fs.mkdir(SESSIONS_DIR, { recursive: true });
  await fs.mkdir(LOGS_DIR, { recursive: true });
}

/* ───────────── sesiones ───────────── */

export function sessionFile(id) {
  return path.join(SESSIONS_DIR, `${id.replace(/[^\w.-]/g, '_')}.json`);
}

export async function loadSession(id) {
  return readJson(sessionFile(id), null);
}

export async function saveSession(session) {
  session.updatedAt = new Date().toISOString();
  await writeJsonAtomic(sessionFile(session.id), session);
}

export async function listSessionIds() {
  try {
    return (await fs.readdir(SESSIONS_DIR))
      .filter((f) => f.endsWith('.json'))
      .map((f) => f.slice(0, -5));
  } catch {
    return [];
  }
}

/* ───────────── logs ───────────── */

/** Log vivo de la sesión (append-only, nunca se trunca). */
export async function appendSessionLog(sessionId, entry) {
  const file = path.join(LOGS_DIR, `session_log_${sessionId.replace(/[^\w.-]/g, '_')}.jsonl`);
  await fs.appendFile(file, `${JSON.stringify(entry)}\n`);
}

/** Volcado maestro de un bloque completo antes de resetear. */
export async function dumpHistoryBlock(sessionId, block, reason) {
  const stamp = new Date().toISOString().replace(/[:.]/g, '-');
  const file = path.join(LOGS_DIR, `full_history_${sessionId.replace(/[^\w.-]/g, '_')}_${stamp}.jsonl`);
  const lines = block.map((e) => JSON.stringify(e)).join('\n');
  await fs.appendFile(file, `${lines}\n`);
  await appendSessionLog(sessionId, {
    type: 'dump',
    reason,
    file: path.basename(file),
    entries: block.length,
    at: new Date().toISOString(),
  });
  return file;
}

/** Poda de logs antiguos (retención configurable). */
export async function pruneLogs(days) {
  const cutoff = Date.now() - days * 86_400_000;
  let removed = 0;
  try {
    for (const file of await fs.readdir(LOGS_DIR)) {
      const full = path.join(LOGS_DIR, file);
      const stat = await fs.stat(full);
      if (stat.mtimeMs < cutoff) {
        await fs.unlink(full);
        removed += 1;
      }
    }
  } catch {
    /* dir vacío */
  }
  return removed;
}

/* ───────────── pool ───────────── */

export async function loadPool() {
  return readJson(POOL_FILE, { accounts: [], activeId: null });
}

export async function savePool(pool) {
  await writeJsonAtomic(POOL_FILE, pool);
}
