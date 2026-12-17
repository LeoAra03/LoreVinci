export interface ScenePalette { background: string; ink: string; accent: string; mood: string }

const PALETTES: ScenePalette[] = [
  { background: "#192127", ink: "#f0eadc", accent: "#d9a441", mood: "bruma" },
  { background: "#202018", ink: "#f3ead2", accent: "#b85d47", mood: "ocaso" },
  { background: "#171f2a", ink: "#e5edf3", accent: "#75a8b5", mood: "noche" },
  { background: "#211b27", ink: "#f2e6ed", accent: "#bb87a5", mood: "umbral" },
];

function hash(seed: string): number {
  let value = 2166136261;
  for (const char of seed) value = Math.imul(value ^ char.codePointAt(0)!, 16777619);
  return value >>> 0;
}

export function paletteFor(seed: string): ScenePalette {
  return PALETTES[hash(seed) % PALETTES.length];
}
