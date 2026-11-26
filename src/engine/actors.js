const ARCHETYPES = [
  { role: 'aliado', goals: ['proteger al jugador', 'salir del problema'], fear: 'quedarse sola' },
  { role: 'rival', goals: ['demostrar superioridad', 'quitarle algo al jugador'], fear: 'ser humillado' },
  { role: 'autoridad', goals: ['restablecer el orden', 'cubrir el fallo propio'], fear: 'perder el control' },
  { role: 'informante', goals: ['vender lo que sabe', 'sobrevivir'], fear: 'que la descubran' },
  { role: 'depredador', goals: ['acorralar', 'cobrar la deuda'], fear: 'la luz y el ruido' },
];

export function makeNpc(rng, { name, role, location } = {}) {
  const archetype = ARCHETYPES[Math.floor(rng() * ARCHETYPES.length)];
  return {
    id: `npc_${Math.floor(rng() * 1e9).toString(36)}`,
    name: name || 'Figura sin nombre',
    role: role || archetype.role,
    location,
    goals: archetype.goals,
    fear: archetype.fear,
    secret: 'guarda algo que no ha dicho',
    disposition: 0,
    voice: {
      register: ['seco', 'ampuloso', 'cortante', 'meloso', 'cansado'][Math.floor(rng() * 5)],
      tic: ['repite la última palabra', 'habla en imperativos', 'nunca dice el nombre del jugador', 'cuenta hasta tres antes de responder'][Math.floor(rng() * 4)],
      taboo: 'no habla de su pasado',
    },
    status: 'activo',
  };
}

/** Ficha de voz: lo que hace que cada NPC suene distinto y no se funda con otro. */
export function voiceCard(npc) {
  const lines = [
    `## ${npc.name} (${npc.role}, ${npc.status}, disp ${npc.disposition >= 0 ? '+' : ''}${npc.disposition})`,
    `- quiere: ${npc.goals.join('; ')}`,
    `- teme: ${npc.fear}`,
    `- oculta: ${npc.secret}`,
    `- habla: registro ${npc.voice.register}; tic: ${npc.voice.tic}; evita: ${npc.voice.taboo}`,
  ];
  return lines.join('\n');
}

export function presentNpcs(state) {
  return state.npcs.filter((n) => n.status !== 'muerto' && n.location === state.world.location);
}

/** Agenda propia: cada NPC persigue su objetivo aunque el jugador no interactúe. */
export function npcTurn(state, rng) {
  const events = [];
  for (const npc of presentNpcs(state)) {
    const roll = rng();
    if (roll < 0.22) {
      events.push(`${npc.name} avanza su agenda (${npc.goals[0]}) sin esperar al jugador.`);
      if (npc.disposition > 0) npc.disposition = Math.min(3, npc.disposition + 1);
      else npc.disposition = Math.max(-3, npc.disposition - 1);
    } else if (roll < 0.32) {
      events.push(`${npc.name} deja entrever su secreto sin confirmarlo.`);
    }
  }
  return events;
}

export function adjustDisposition(state, name, delta) {
  const npc = state.npcs.find((n) => n.name.toLowerCase() === String(name).toLowerCase());
  if (npc) npc.disposition = Math.max(-3, Math.min(3, npc.disposition + delta));
}
