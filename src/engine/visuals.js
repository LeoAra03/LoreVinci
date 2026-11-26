import engine from './settings.js';
import { palette, backgroundFor, detectWork } from './ip.js';
import { rngFor } from './rng.js';
import { phase } from './world.js';

const MOODS = {
  calma: 'luz suave, aire quieto',
  tensa: 'sombras marcadas, contraste alto',
  violenta: 'polvo en suspensión, rojo en los bordes',
  misterio: 'bruma densa, detalle fuera de foco',
  duelo: 'composición centrada, cielo abierto',
};

function moodOf(state) {
  if (state.pc.hp.cur <= 2) return 'violenta';
  const tension = state.scene?.tension || 0;
  if (tension >= 3) return 'violenta';
  if (tension === 2) return 'tensa';
  if (state.scene?.stakes?.includes('secreto')) return 'misterio';
  if (state.mode === 'death') return 'duelo';
  return 'calma';
}

/** Ficha visual de la escena para el renderer y para generación de imagen. */
export function sceneVisual(state, sessionId) {
  const rng = rngFor(sessionId, state.turn, 'visual');
  const key = state.workKey || detectWork(state.systemPrompt || '') || null;
  const mood = moodOf(state);

  const prompt = `${backgroundFor(key, rng, MOODS[mood])}, ${state.world.location}, ${phase(state.world.hour)}, ` +
    'ilustración atmosférica, sin texto, sin personajes en primer plano';

  return {
    work: key,
    palette: palette(key),
    mood,
    phase: phase(state.world.hour),
    location: state.world.location,
    prompt,
    imageUrl:
      `https://image.pollinations.ai/prompt/${encodeURIComponent(prompt)}` +
      `?width=1280&height=720&nologo=true&seed=${state.turn}`,
    parallax: engine.parallax !== false,
  };
}
