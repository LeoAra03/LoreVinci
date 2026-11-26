import fs from 'node:fs/promises';
import path from 'node:path';
import crypto from 'node:crypto';

export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** Backoff exponencial con jitter. */
export function backoff(attempt, baseMs = 800) {
  const raw = baseMs * 2 ** attempt;
  return Math.round(raw * (0.7 + Math.random() * 0.6));
}

/** Mutex de un solo carril: serializa secciones críticas (swap, escrituras). */
export class Mutex {
  #tail = Promise.resolve();
  busy = false;

  run(fn) {
    const result = this.#tail.then(fn, fn);
    this.#tail = result.then(() => undefined, () => undefined);
    this.busy = true;
    result.finally(() => {
      this.busy = false;
    }).catch(() => {});
    return result;
  }
}

export function randomPassword(length = 20) {
  const alphabet = 'ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%';
  const bytes = crypto.randomBytes(length);
  return Array.from(bytes, (b) => alphabet[b % alphabet.length]).join('');
}

export function uuid() {
  return crypto.randomUUID();
}

/** Estimación conservadora de tokens (≈4 caracteres/token + holgura). */
export function estimateTokens(messages) {
  let chars = 0;
  for (const m of messages) {
    if (typeof m.content === 'string') chars += m.content.length;
    else if (Array.isArray(m.content)) {
      for (const part of m.content) chars += (part?.text || '').length;
    }
  }
  return Math.ceil(chars / 3.6);
}

/** Escritura atómica: escribe a .tmp y renombra. */
export async function writeJsonAtomic(file, value) {
  await fs.mkdir(path.dirname(file), { recursive: true });
  const tmp = `${file}.${process.pid}.tmp`;
  await fs.writeFile(tmp, JSON.stringify(value, null, 2), { mode: 0o600 });
  await fs.rename(tmp, file);
}

export async function readJson(file, fallback) {
  try {
    return JSON.parse(await fs.readFile(file, 'utf8'));
  } catch {
    return fallback;
  }
}

/** Recorta por longitud de caracteres respetando el final (lo más reciente). */
export function tailByChars(text, maxChars) {
  if (text.length <= maxChars) return text;
  return `…${text.slice(text.length - maxChars)}`;
}

export function maskKey(key) {
  if (!key) return '(sin clave)';
  return `${key.slice(0, 8)}…${key.slice(-4)}`;
}
