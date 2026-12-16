// Escala de texto: 100–200 % en pasos de 25 (§8 del encargo).

export const SCALE_MIN = 100;
export const SCALE_MAX = 200;
export const SCALE_STEP = 25;

/** Da un paso de escala (dir = +1 o -1) respetando los límites. */
export function stepScale(scale: number, dir: 1 | -1): number {
  const next = scale + dir * SCALE_STEP;
  return Math.min(SCALE_MAX, Math.max(SCALE_MIN, next));
}
