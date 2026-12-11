import { d100 } from '../lib/rng.js';

export const BANDS = [
  { max: 10, label: 'pifia' },
  { max: 40, label: 'fallo' },
  { max: 70, label: 'éxito parcial' },
  { max: 90, label: 'éxito' },
  { max: 100, label: 'crítico' }
];

export function band(roll) {
  return BANDS.find((b) => roll <= b.max).label;
}

// Letalidad alta = mundo más letal = objetivo MÁS duro (menor).
export function difficultyFor(run) {
  return Math.max(5, Math.min(95, 55 - (run.lethality - 3) * 7));
}

export function roll(run, seed) {
  const r = d100(seed);
  const target = difficultyFor(run);
  const b = band(r);
  const ok = r <= target;
  const crit = b === 'crítico';
  const fumble = b === 'pifia';
  return { roll: r, target, band: b, ok: ok || crit, crit, fumble };
}

export function adapt(run, result) {
  if (result.ok) run.streak += 1;
  else run.streak = 0;

  if (run.streak >= 5) { run.lethality = Math.min(6, run.lethality + 1); run.streak = 0; }

  if (result.ok) run.fails = 0;
  else run.fails += 1;

  if (run.fails >= 3) { run.deaths += 1; run.fails = 0; }

  if (run.deaths >= 2) { run.lethality = Math.max(1, run.lethality - 1); run.deaths = 0; }
  return run;
}

export function render(result) {
  return `d100 → ${result.roll} · objetivo ${result.target} · ${result.band}`;
}
