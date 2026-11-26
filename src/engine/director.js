import engine from './settings.js';
import { renderCanon, addFact } from './canon.js';
import { voiceCard, presentNpcs } from './actors.js';
import { renderClocks, renderWorld, moveTo, advanceTime, addClock } from './world.js';
import { renderArcs, plantSeed, advanceBeat, dueSeeds } from './arcs.js';
import { classifyAction, resolve, damageFor, deathSave, twistChance } from './dice.js';
import { passiveTurn, activeTurn, isPassive } from './consequences.js';
import { rngFor } from './rng.js';
import { extract } from './extract.js';
import { openScene, beatScene, breathingScene, renderScene } from './scene.js';
import { bootstrapPc } from './setup.js';
import { deathDirective, closeDeath } from './death.js';
import { detectWork, isParody, isCrossover, buildWorkBlock } from './ip.js';
import { workSheet } from '../web.js';
import { styleBlock, bannedBlock } from './style.js';
import { detectRepeats } from './repetition.js';
import { rollTable } from './tables.js';

const TITLES = {
  jjk: 'Jujutsu Kaisen', dbz: 'Dragon Ball Z', seiya: 'Saint Seiya',
  digimon: 'Digimon Adventure', pokemon: 'Pokemon', bleach: 'Bleach',
};

const CONTRACT = `Eres el DIRECTOR de una partida de rol por texto. No eres asistente: eres el mundo.
AUTORIDAD: decides lo que ocurre. El jugador solo declara intentos. Puedes hacerle fallar y matarle.
COHERENCIA: el CANON es ley. Si algo no está, invéntalo una vez y quedará fijado.
PERSONAJES: cada NPC tiene agenda, miedo y secreto. Actúan solos y hablan con su registro.
CONSECUENCIAS: toda acción cobra precio. Si el jugador no actúa, el mundo avanza igual.
MUERTE: es definitiva. Sin deux ex machina.
INMERSIÓN: ${engine.pov} persona, presente, sensorial. Sin meta, sin listas, sin resúmenes.
EXTENSIÓN: ${engine.targetWords} palabras (máx. ${engine.maxWords}).`;

const SETUP_BLOCK = `FASE DE APERTURA: aún no hay ficha. En tu primera respuesta establece en 4–6 líneas el mundo, el papel del jugador y una presión inmediata; deduce un concepto plausible del personaje a partir del mensaje del jugador y deja que la primera decisión importe.
Escribe en el mismo idioma del jugador.`;

async function enrich(state, window) {
  const blocks = [];
  const haystack = `${state.systemPrompt || ''} ${window[0]?.content || ''}`;

  if (engine.webEnabled) {
    const key = state.workKey || detectWork(haystack);
    if (key) {
      state.workKey = key;
      blocks.push(buildWorkBlock(key, { parody: isParody(haystack), crossover: isCrossover(haystack) }));
      const sheet = await workSheet(TITLES[key] || key);
      if (sheet) blocks.push(`FICHA CANÓNICA (internet, no contradecir)\n${sheet}`);
    }
  }

  blocks.push(bannedBlock(detectRepeats(window)));

  if (state.turn % 5 === 0) {
    const rng = rngFor(state.seed, state.turn, 'table');
    const extra = rollTable(rng, state.stats.lastDegree === 'pifia' ? 'complicacion' : 'giro');
    if (extra) blocks.push(`TABLA (introdúcelo con naturalidad): ${extra}`);
  }
  return blocks;
}

function pcSheet(state) {
  const pc = state.pc;
  return [
    `${pc.name} — ${pc.concept}`,
    `HP ${pc.hp.cur}/${pc.hp.max} · cuerpo ${pc.stats.cuerpo} mente ${pc.stats.mente} social ${pc.stats.social} suerte ${pc.stats.suerte}`,
    pc.conditions.length ? `Estados: ${pc.conditions.join(', ')}` : '',
    pc.inventory.length ? `Lleva: ${pc.inventory.join(', ')}` : 'Sin nada encima',
    pc.traits.length ? `Rasgos: ${pc.traits.join(', ')}` : '',
  ].filter(Boolean).join('\n');
}

/** Prepara el turno: mecánica, mundo, prompt. */
export async function beforeTurn(state, userText, window = []) {
  const rng = rngFor(state.seed, state.turn, 'turn');
  state.turn += 1;

  if (!state.scene) openScene(state, rng);

  const passive = isPassive(userText);
  const notes = passive ? passiveTurn(state, rng) : [];
  const action = passive ? { risky: false } : classifyAction(userText);

  let result = null;
  if (action.risky) {
    result = resolve({
      statValue: state.pc.stats[action.stat] ?? 5,
      difficulty: action.difficulty,
      tension: state.scene?.tension || 0,
      rng,
    });
    state.stats.lastDegree = result.degree;
    if (result.degree === 'critico') state.stats.crits += 1;
    if (result.degree === 'pifia') state.stats.botches += 1;

    notes.push(...activeTurn(state, rng, result.degree));

    if (result.degree === 'fallo' || result.degree === 'pifia') {
      const dmg = damageFor(result.degree, rng);
      state.pc.hp.cur = Math.max(0, state.pc.hp.cur - dmg);
      notes.push(`Daño recibido: ${dmg} (HP ${state.pc.hp.cur}/${state.pc.hp.max}).`);
      if (dmg >= 4) state.pc.conditions.push('herida abierta');
    }
  }

  // Tiradas de muerte mientras hp = 0. Tres fallos consolidan la muerte.
  if (state.pc.hp.cur <= 0 && state.mode !== 'death') {
    const save = deathSave(rng, { wounded: state.pc.conditions.length });
    if (save.survived) {
      notes.push(`Tirada de muerte ${save.roll}/${save.target}: se aferra al filo.`);
    } else {
      state.pc.deathSaves += 1;
      if (state.pc.deathSaves >= engine.deathSaves) {
        state.mode = 'death';
        notes.push(`Tirada de muerte ${save.roll}/${save.target}: FALLA (${state.pc.deathSaves}/${engine.deathSaves}). Muere.`);
      } else {
        notes.push(`Tirada de muerte ${save.roll}/${save.target}: FALLA (${state.pc.deathSaves}/${engine.deathSaves}). Cada vez más cerca.`);
      }
    }
  }

  if (!passive && result && twistChance(rng, state.scene?.tension || 0)) {
    notes.push('Introduce un giro no anunciado.');
  }

  const beat = beatScene(state, rng);
  if (beat.closed) notes.push('La escena se cierra: cambia de lugar o de presión.');
  if (beat.breathingDue) notes.push('Escena de respiro: baja el ritmo.');

  const blocks = [CONTRACT];

  if (state.mode === 'death') {
    blocks.push(deathDirective(state));
  } else {
    if (state.mode === 'setup') blocks.push(SETUP_BLOCK);
    blocks.push(...(await enrich(state, window)));
    blocks.push(`CANON\n${renderCanon(state) || '(vacío)'}`);
    blocks.push(`FICHA\n${pcSheet(state)}`);
    const npcs = presentNpcs(state).slice(0, 6);
    if (npcs.length) blocks.push(`PRESENTES\n${npcs.map(voiceCard).join('\n\n')}`);
    blocks.push(`ESCENA\n${renderWorld(state)}\n${renderScene(state)}\n${renderClocks(state) || 'sin relojes'}`);
    blocks.push(`ESTRUCTURA\n${renderArcs(state, rng)}`);
    blocks.push(styleBlock(state, { passive, degree: result?.degree ?? null }));
  }

  if (result) {
    blocks.push(
      `RESULTADO MECÁNICO\nAcción ${action.stat} · ${result.roll} vs ${result.target} → ${result.degree.toUpperCase()}\n` +
        `Narra exactamente ese grado. ${notes.join(' ')}`,
    );
  } else if (notes.length) {
    blocks.push(`SUCESOS EN CURSO\n${notes.join('\n')}`);
  }

  blocks.push(`TURNO DEL JUGADOR\n${userText}`);

  return {
    prompt: blocks.join('\n\n---\n\n'),
    death: state.mode === 'death',
    passive,
  };
}

/** Aplica lo extraído y mantiene la estructura. */
export async function afterTurn(state, userText, assistantText) {
  if (state.mode === 'setup') {
    bootstrapPc(state, userText, assistantText);
    return state;
  }

  if (state.mode === 'death') {
    closeDeath(state);
    return state;
  }

  const rng = rngFor(state.seed, state.turn, 'after');
  const patch = await extract(userText, assistantText, state);

  if (patch) {
    if (patch.hpDelta) state.pc.hp.cur = Math.max(0, Math.min(state.pc.hp.max, state.pc.hp.cur + patch.hpDelta));
    for (const c of patch.conditionsAdd || []) if (!state.pc.conditions.includes(c)) state.pc.conditions.push(c);
    for (const c of patch.conditionsRemove || []) state.pc.conditions = state.pc.conditions.filter((x) => x !== c);
    for (const i of patch.inventoryAdd || []) state.pc.inventory.push(i);
    for (const i of patch.inventoryRemove || []) {
      const idx = state.pc.inventory.indexOf(i);
      if (idx >= 0) state.pc.inventory.splice(idx, 1);
    }
    if (patch.location) moveTo(state, patch.location, rng);
    if (patch.timeHours) advanceTime(state, rng);
    if (patch.xp) state.pc.xp += patch.xp;
    for (const tick of patch.clockTicks || []) {
      const clock = state.clocks.find((c) => c.label === tick.label);
      if (clock) clock.value = Math.min(clock.max, Math.max(0, clock.value + Number(tick.delta || 1)));
    }
    for (const fact of patch.canonAdd || []) if (fact?.fact) addFact(state, fact);
    for (const upd of patch.npcUpdates || []) {
      const npc = state.npcs.find((n) => n.name.toLowerCase() === String(upd.name || '').toLowerCase());
      if (!npc) continue;
      if (Number.isFinite(upd.disposition_delta)) npc.disposition = Math.max(-3, Math.min(3, npc.disposition + upd.disposition_delta));
      if (['activo', 'herido', 'ausente', 'muerto'].includes(upd.status)) npc.status = upd.status;
      if (upd.secret) npc.secret = String(upd.secret).slice(0, 200);
    }
    if (patch.sceneClose) state.scene = null;
  }

  // Estructura: beats, semillas, relojes de fondo.
  const beat = advanceBeat(state);
  if (beat.newAct) {
    plantSeed(state, rng);
    addClock(state, { label: `presión del acto ${beat.newAct}`, max: 8, stakes: 'el acto gira en contra' });
  }
  for (const seed of dueSeeds(state)) seed.paid = true;
  if (state.arcs.beat === 1) plantSeed(state, rng);

  // Subida de nivel por experiencia acumulada.
  if (state.pc.xp >= 40) {
    state.pc.xp -= 40;
    state.pc.hp.max += 2;
    state.pc.hp.cur = state.pc.hp.max;
    const key = Object.keys(state.pc.stats)[Math.floor(rng() * 4)];
    state.pc.stats[key] = Math.min(10, state.pc.stats[key] + 1);
    state.pc.traits.push('endurecido');
  }

  if (state.scene && state.scene.breathing && state.scene.beats > 3) {
    state.scene = null;
    breathingScene(state);
  }

  return state;
}
