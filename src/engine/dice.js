import engine from './settings.js';
import { roll100, chance } from './rng.js';

const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));

const RISKY = [
  [/atac|golpe|dispar|apuñal|embist|acuchill/i, 'cuerpo', 20],
  [/huir|escap|corr|salt|trep|esquiv|nadar|arrastr/i, 'cuerpo', 18],
  [/forz|empuj|derrib|romp|arranc|sostener/i, 'cuerpo', 16],
  [/persuad|convenc|negoci|miente|engañ|intimid|seduc|calmar/i, 'social', 18],
  [/investig|examin|analiz|deduc|record|leer|rastrear/i, 'mente', 16],
  [/hurt|robar|sigil|abrir cerrad|desactiv/i, 'mente', 20],
];

/** ¿El mensaje declara una acción con riesgo? */
export function classifyAction(text) {
  for (const [re, stat, difficulty] of RISKY) {
    if (re.test(text)) return { risky: true, stat, difficulty };
  }
  return { risky: false };
}

/**
 * Resolución por debajo del objetivo (d100 roll-under).
 * El motor decide; el modelo solo narra el grado obtenido.
 */
export function resolve({ statValue, difficulty = 15, tension = 0, modifier = 0, rng }) {
  const target = clamp(
    50 + (statValue - 5) * 8 - difficulty - tension * 2 + modifier,
    5,
    95,
  );
  const roll = roll100(rng);

  let degree;
  if (roll >= 96) degree = 'pifia';
  else if (roll <= Math.max(3, Math.round(target * 0.1))) degree = 'critico';
  else if (roll <= target) degree = 'exito';
  else if (roll <= target + 12) degree = 'parcial';
  else degree = 'fallo';

  return { roll, target, degree, margin: roll - target };
}

/** Daño entrante, escalado por letalidad y por el grado del fallo. */
export function damageFor(degree, rng, base = 2) {
  const scale = { critico: 0, exito: 0, parcial: 1, fallo: 1.6, pifia: 2.6 }[degree] ?? 1;
  const amount = Math.round((base + rng() * 3) * scale * (engine.lethality / 3));
  return Math.max(0, amount);
}

/**
 * Tirada de muerte: se repite mientras hp = 0. Tres fallos = muerte.
 */
export function deathSave(rng, { wounded = 0 } = {}) {
  const target = clamp(engine.deathSaveTarget - wounded * 5, 10, 90);
  const roll = roll100(rng);
  return { roll, target, survived: roll <= target };
}

export const CRIT_BONUS = 1.25;
export const isBotch = (degree) => degree === 'pifia';
export const isSetback = (degree) => degree === 'fallo' || degree === 'pifia';

export function twistChance(rng, tension) {
  return chance(rng, Math.min(35, 8 + tension * 4));
}
