import { Mutex, uuid, estimateTokens } from './util.js';
import { loadSession, saveSession, listSessionIds } from './store.js';
import { log } from './logger.js';

const cache = new Map();
const locks = new Map();

function lockFor(id) {
  if (!locks.has(id)) locks.set(id, new Mutex());
  return locks.get(id);
}

export function newSession(id = uuid()) {
  return {
    id,
    createdAt: new Date().toISOString(),
    updatedAt: new Date().toISOString(),
    interactionCount: 0,
    totalInteractions: 0,
    systemPrompt: '',
    continuitySummary: '',
    window: [],
    lastKeyId: null,
    provisioning: false,
    generation: 0,
    lastError: null,
    engine: null,
  };
}

export async function getSession(id) {
  if (cache.has(id)) return cache.get(id);
  const stored = await loadSession(id);
  const session = stored || newSession(id);
  cache.set(id, session);
  return session;
}

export async function withSession(id, fn) {
  const session = await getSession(id);
  return lockFor(id).run(async () => {
    const result = await fn(session);
    await saveSession(session);
    return result;
  });
}

/** Añade un mensaje a la ventana activa y aplica el tope. */
export function pushToWindow(session, message, maxWindow) {
  session.window.push(message);
  if (session.window.length > maxWindow) {
    session.window.splice(0, session.window.length - maxWindow);
  }
}

export function windowTokens(session) {
  return estimateTokens(session.window);
}

export async function listSessions() {
  const ids = await listSessionIds();
  const out = [];
  for (const id of ids) {
    const s = await getSession(id);
    out.push({
      id: s.id,
      interactionCount: s.interactionCount,
      totalInteractions: s.totalInteractions,
      windowMessages: s.window.length,
      hasSummary: Boolean(s.continuitySummary),
      updatedAt: s.updatedAt,
    });
  }
  return out.sort((a, b) => b.updatedAt.localeCompare(a.updatedAt));
}

export function evict(id) {
  cache.delete(id);
  log.debug('session', `sesión ${id} fuera de caché`);
}

export const isBusy = (id) => locks.has(id) && locks.get(id).busy === true;
