import config from './config.js';
import log from './logger.js';
import { dumpHistoryBlock } from './store.js';
import { buildContinuitySummary } from './summarizer.js';

const blocks = new Map(); // sessionId -> entries acumuladas del ciclo actual

function blockFor(sessionId) {
  if (!blocks.has(sessionId)) blocks.set(sessionId, []);
  return blocks.get(sessionId);
}

export function record(sessionId, role, content) {
  blockFor(sessionId).push({ role, content, at: new Date().toISOString() });
}

export function cycleSize(sessionId) {
  return blockFor(sessionId).length;
}

/** ¿Toca resetear el contexto? */
export function shouldReset(session) {
  return session.interactionCount >= config.continuity.resetAt;
}

/**
 * Ciclo de compresión: volcado maestro → resumen → devuelve el resumen.
 * El reset ya no pierde la mecánica: el estado del motor viaja en el volcado
 * y sobrevive intacto en la sesión.
 */
export async function compress(session, reason) {
  const block = blockFor(session.id);
  const dump = block.length
    ? block.slice(-config.continuity.dumpChunk)
    : session.window.map((m) => ({ role: m.role, content: String(m.content), at: new Date().toISOString() }));

  // Cabecera con el estado mecánico completo: es la memoria real.
  const header = { type: 'engine_state', at: new Date().toISOString(), state: session.engine || null };
  const file = await dumpHistoryBlock(session.id, [header, ...dump], reason);
  log.ok('memory', `volcado de ${dump.length} entradas + estado → ${file}`);

  const summary = await buildContinuitySummary(session, dump);

  blocks.set(session.id, []);
  session.generation += 1;
  return summary;
}

/** Ventana reconstruida: resumen + últimos N literales. */
export function rebuildWindow(session, summary) {
  const keep = session.window.slice(-config.continuity.keepLiteral);
  session.continuitySummary = summary;
  session.window = keep;
  session.interactionCount = 0;
  log.ok('memory', `ventana reconstruida: resumen + ${keep.length} literales`);
  return session;
}

export function resetCycle(sessionId) {
  blocks.delete(sessionId);
}
