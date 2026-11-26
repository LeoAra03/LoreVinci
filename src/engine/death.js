import engine from './settings.js';
import { addFact } from './canon.js';
import { blankState } from './state.js';

const EPILOGUE = `MUERTE CONFIRMADA. Narra el final en 8-12 líneas: el último instante sensorial,
lo que se rompe, quién lo ve. Sin rescate. Cierra con la imagen del cuerpo o del hueco que deja.`;

export function deathDirective(state) {
  return `${EPILOGUE}\nLlevaba: ${state.pc.inventory.join(', ') || 'nada'}.`;
}

/** Cierra la muerte: registra, y prepara sucesor o reinicio. */
export function closeDeath(state) {
  const pc = state.pc;
  state.deaths += 1;

  addFact(state, {
    fact: `${pc.name || 'El jugador'} murió en ${state.world.location}, día ${state.world.day}.`,
    scope: 'personaje',
    weight: 5,
  });

  for (const npc of state.npcs) {
    if (npc.disposition > 0) {
      npc.goals.unshift('honrar o vengar al caído');
      npc.disposition = Math.max(-3, npc.disposition - 1);
    }
  }

  // Deudas heredadas, no objetos (criterio 47).
  const debts = state.canon.filter((c) => /deuda|debe|promet/i.test(c.fact)).slice(-3);
  const carried = pc.inventory.slice(0, 3);

  if (engine.onDeath === 'restart') {
    const fresh = blankState(state.seed.toString());
    state.pc = fresh.pc;
    state.mode = 'setup';
    state.scene = null;
    return { mode: 'setup' };
  }

  const previous = pc.name || 'el anterior';
  state.pc = {
    ...blankState(state.seed.toString()).pc,
    name: 'Alguien nuevo',
    concept: `hereda la deuda de ${previous}`,
    hp: { cur: 9, max: 9 },
    inventory: carried,
    deathSaves: 0,
  };
  state.canon.push(...debts);
  state.mode = 'play';
  state.scene = null;
  return { mode: 'successor', inherited: debts.length };
}
