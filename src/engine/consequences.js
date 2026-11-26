import engine from './settings.js';
import { advanceTime, tickClocks } from './world.js';
import { npcTurn } from './actors.js';
import { twistChance } from './dice.js';

const PASSIVE_RE = /^(?:\.{2,}|…|\(?esper[oa]\)?|\(?sigo\)?|\(?contin[uú]o\)?|nada|paso|observo en silencio)$/i;

export function isPassive(text) {
  const clean = String(text).trim();
  return clean.length <= 24 && PASSIVE_RE.test(clean);
}

/**
 * Turno sin acción: el mundo no espera. Sube relojes, mueve el tiempo,
 * los NPC actúan y puede saltar un giro.
 */
export function passiveTurn(state, rng) {
  const notes = [];
  state.stats.passiveTurns += 1;

  notes.push(`El tiempo avanza: ${advanceTime(state, rng)}.`);

  const ticks = state.stats.passiveTurns >= engine.passiveTurnsToEscalate ? 2 : 1;
  for (const fired of tickClocks(state, ticks)) {
    notes.push(`El reloj «${fired.label}» se cierra: ${fired.stakes || 'algo cambia para siempre'}.`);
    state.clocks = state.clocks.filter((c) => c.id !== fired.id);
  }

  notes.push(...npcTurn(state, rng));

  if (twistChance(rng, 6)) {
    notes.push('Algo inesperado irrumpe en la escena sin aviso.');
  }

  return notes;
}

/** Turno activo: consecuencia proporcional al grado obtenido. */
export function activeTurn(state, rng, degree) {
  const notes = [];
  if (degree === 'pifia') {
    notes.push('Consecuencia grave: la acción empeora la situación.');
    for (const fired of tickClocks(state, 2)) {
      notes.push(`El reloj «${fired.label}» se cierra: ${fired.stakes || 'el coste llega ya'}.`);
      state.clocks = state.clocks.filter((c) => c.id !== fired.id);
    }
  } else if (degree === 'fallo') {
    notes.push('La acción no basta: algo se pierde o se retrasa.');
    tickClocks(state, 1);
  } else if (degree === 'parcial') {
    notes.push('Éxito con precio: consigue lo buscado y algo se cobra.');
  }
  notes.push(...npcTurn(state, rng));
  return notes;
}
