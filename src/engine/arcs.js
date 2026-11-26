const ACTS = [
  { n: 1, name: 'Anclaje', beats: 6, hours: 30, tone: 'cotidiano con grietas' },
  { n: 2, name: 'Complicación', beats: 8, hours: 45, tone: 'presión creciente, alianzas dudosas' },
  { n: 3, name: 'Descenso', beats: 8, hours: 45, tone: 'pérdidas reales, reglas del mundo más duras' },
  { n: 4, name: 'Crisis', beats: 8, hours: 50, tone: 'todo se cobra, decisiones irreversibles' },
  { n: 5, name: 'Resolución', beats: 6, hours: 30, tone: 'cierre con cicatrices visibles' },
];

const SEEDS = [
  'un objeto cotidiano que reaparecerá cargado de significado',
  'una deuda menor que alguien cobrará en el peor momento',
  'una frase oída al pasar que luego resulta literal',
  'un personaje secundario que observa y recuerda',
  'una puerta, ruta o salida que se menciona una sola vez',
];

export function actInfo(state) {
  return ACTS[Math.min(ACTS.length - 1, state.arcs.act - 1)];
}

export function advanceBeat(state) {
  state.arcs.beat += 1;
  const act = actInfo(state);
  if (state.arcs.beat >= act.beats) {
    state.arcs.beat = 0;
    if (state.arcs.act < ACTS.length) {
      state.arcs.act += 1;
      state.arcs.sceneIndex = 0;
      return { newAct: state.arcs.act };
    }
  }
  return { newAct: null };
}

export function plantSeed(state, rng) {
  if (state.arcs.foreshadowing.filter((f) => !f.paid).length >= 4) return null;
  const seed = {
    id: `f_${Date.now().toString(36)}`,
    text: SEEDS[Math.floor(rng() * SEEDS.length)],
    plantedAct: state.arcs.act,
    payoffAct: state.arcs.act + 1 + Math.floor(rng() * 2),
    paid: false,
  };
  state.arcs.foreshadowing.push(seed);
  return seed;
}

export function dueSeeds(state) {
  return state.arcs.foreshadowing.filter((f) => !f.paid && f.payoffAct <= state.arcs.act);
}

export function paySeed(state, id) {
  const seed = state.arcs.foreshadowing.find((f) => f.id === id);
  if (seed) seed.paid = true;
}

export function renderArcs(state, rng) {
  const act = actInfo(state);
  const seeds = dueSeeds(state);
  const lines = [`Acto ${state.arcs.act}/${ACTS.length} — ${act.name} (${act.tone}) · beat ${state.arcs.beat + 1}/${act.beats}`];
  if (seeds.length) lines.push(`COSECHA pendiente: ${seeds.map((s) => s.text).join(' | ')}`);
  else if (state.arcs.beat === 0) lines.push('Siembra: introduce un detalle que pagará más adelante.');
  return lines.join('\n');
}
