import { pick } from './rng.js';
import { presentNpcs, makeNpc } from './actors.js';
import { rollTable } from './tables.js';

const STAKES = [
  'algo se pierde si no actúas ahora',
  'hay un testigo que puede hablar',
  'el tiempo del lugar se agota',
  'alguien espera una respuesta tuya',
  'un secreto está a punto de salir',
];

export function openScene(state, rng) {
  if (state.npcs.filter((n) => n.location === state.world.location && n.status === 'activo').length === 0) {
    state.npcs.push(makeNpc(rng, { location: state.world.location }));
  }

  state.scene = {
    id: `sc_${Date.now().toString(36)}`,
    location: state.world.location,
    stakes: pick(rng, STAKES),
    tension: 1,
    beats: 0,
    breathing: false,
    hook: rollTable(rng, 'encuentro'),
  };
  state.arcs.sceneIndex += 1;
  return state.scene;
}

export function beatScene(state, rng) {
  const scene = state.scene;
  if (!scene) return { closed: false };

  scene.beats += 1;
  if (scene.beats >= 3) scene.tension = Math.min(3, scene.tension + 1);

  const limit = scene.breathing ? 4 : 6 + Math.floor(rng() * 5);
  const forced = scene.beats >= limit;

  // Escena de respiro cada dos tensas (criterio 75).
  const breathingDue = !scene.breathing && state.arcs.sceneIndex > 0 && state.arcs.sceneIndex % 3 === 0;

  if (forced) {
    state.scene = null;
    return { closed: true, breathingDue };
  }
  return { closed: false, breathingDue };
}

export function breathingScene(state) {
  state.scene = {
    id: `sc_${Date.now().toString(36)}`,
    location: state.world.location,
    stakes: 'nada urgente, por ahora',
    tension: 0,
    beats: 0,
    breathing: true,
    hook: 'alguien charla sin prisa',
  };
  return state.scene;
}

export function renderScene(state) {
  if (!state.scene) return 'Sin escena activa: abre una con presión inmediata.';
  return [
    `Apuesta: ${state.scene.stakes}`,
    `Tensión: ${state.scene.tension}/3 · beat ${state.scene.beats}`,
    state.scene.hook ? `Gancho: ${state.scene.hook}` : '',
  ].filter(Boolean).join('\n');
}

export { presentNpcs };
