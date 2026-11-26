import config from './config.js';
import log from './logger.js';
import { completeSilent } from './upstream.js';
import { tailByChars } from './util.js';

const SYSTEM = `Archivista de una partida de rol. Produce un BLOQUE DE CONTINUIDAD denso para que otro modelo siga la historia sin haberla leído.

Secciones exactas, sin texto extra:

ESTADO_FISICO:
UBICACION:
INVENTARIO:
RELACIONES:
TRAMA:
HILOS_ABIERTOS:
TONO:
REGLAS_ESTABLECIDAS:

No contradigas el estado mecánico que se te entrega: intégralo tal cual. Máximo ${config.continuity.summaryMaxTokens} tokens.`;

function mechanicalDigest(state) {
  if (!state) return '(sin estado mecánico)';
  return [
    `HP ${state.pc.hp.cur}/${state.pc.hp.max}`,
    `estados: ${state.pc.conditions.join(', ') || 'ninguno'}`,
    `lleva: ${state.pc.inventory.join(', ') || 'nada'}`,
    `lugar: ${state.world.location} (día ${state.world.day})`,
    `relojes: ${state.clocks.map((c) => `${c.label} ${c.value}/${c.max}`).join(', ') || 'ninguno'}`,
    `acto ${state.arcs.act}, beat ${state.arcs.beat}`,
    `NPCs: ${state.npcs.map((n) => `${n.name}(${n.status},${n.disposition})`).join(', ') || 'ninguno'}`,
  ].join(' · ');
}

function fallback(session) {
  const tail = session.window.slice(-6).map((m) => `${m.role}: ${String(m.content).slice(0, 300)}`).join('\n');
  return [
    'ESTADO_FISICO: ' + mechanicalDigest(session.engine),
    'UBICACION: ' + (session.engine?.world.location || 'sin datos'),
    'INVENTARIO: ' + (session.engine?.pc.inventory.join(', ') || 'sin datos'),
    'RELACIONES: sin datos nuevos.',
    'TRAMA: continuación directa.',
    'HILOS_ABIERTOS: los relojes activos siguen corriendo.',
    'TONO: mantener el registro.',
    'REGLAS_ESTABLECIDAS: las ya fijadas.',
    '',
    tailByChars(tail, 1500),
  ].join('\n');
}

export async function buildContinuitySummary(session, block) {
  const transcript = block.map((e) => `${e.role.toUpperCase()}: ${e.content}`).join('\n\n');

  try {
    const summary = await completeSilent(
      [
        { role: 'system', content: SYSTEM },
        {
          role: 'user',
          content: [
            `ESTADO MECÁNICO ACTUAL: ${mechanicalDigest(session.engine)}`,
            session.continuitySummary ? `CONTINUIDAD PREVIA:\n${session.continuitySummary}` : '',
            `TRANSCRIPCIÓN:\n${tailByChars(transcript, 60_000)}`,
          ].filter(Boolean).join('\n\n'),
        },
      ],
      { maxTokens: config.continuity.summaryMaxTokens, temperature: config.continuity.summaryTemperature },
    );
    if (!summary.trim()) throw new Error('vacío');
    log.ok('memory', `resumen generado (${summary.length} car.)`);
    return summary.trim();
  } catch (error) {
    log.warn('memory', `resumen degradado: ${error.message}`);
    return fallback(session);
  }
}
