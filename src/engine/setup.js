import { addFact } from './canon.js';
import { makeNpc } from './actors.js';

const STAT_WORDS = {
  cuerpo: [/fuerte|guerrer|soldad|luchador|atleta|cazar|brut/i],
  mente: [/listo|astut|erudit|detective|estrateg|estudios|hacker/i],
  social: [/carism|encant|diplomá|mentiro|actor|lider|seductor/i],
  suerte: [/suerte|apostador|ladrón|ladron|imprevisible/i],
};

/** Extrae ficha inicial del primer intercambio, sin preguntar nada al jugador. */
export function bootstrapPc(state, userText, assistantText) {
  const pc = state.pc;
  pc.name = pc.name || 'Tú';
  pc.concept = pc.concept || userText.slice(0, 90);

  for (const [stat, patterns] of Object.entries(STAT_WORDS)) {
    if (patterns.some((re) => re.test(userText))) pc.stats[stat] = Math.min(10, pc.stats[stat] + 2);
  }
  pc.stats.suerte = Math.max(1, pc.stats.suerte - 1);

  pc.hp.max = 10 + pc.stats.cuerpo;
  pc.hp.cur = pc.hp.max;
  pc.traits = ['recién llegado'];

  addFact(state, { fact: `${pc.name} llega a ${state.world.location} sin historial conocido.`, scope: 'personaje', weight: 4 });
  if (assistantText) {
    addFact(state, { fact: assistantText.slice(0, 240), scope: 'trama', weight: 3 });
  }
  state.npcs.push(makeNpc(Math.random, { location: state.world.location }));
  state.mode = 'play';
}
