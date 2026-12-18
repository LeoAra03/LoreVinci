export interface ScenePalette { background: string; ink: string; accent: string; mood: string }

// Escenas ilustradas en los tokens Circo oscuro aprobados. El ámbar no se usa
// como color decorativo: queda reservado para acciones y estados interactivos.
const PALETTES: ScenePalette[] = [
  { background: "#1b1022", ink: "#251733", accent: "#cbb9dc", mood: "bruma" },
  { background: "#251733", ink: "#2f1e40", accent: "#4a2f63", mood: "ocaso" },
  { background: "#1b1022", ink: "#2f1e40", accent: "#cbb9dc", mood: "noche" },
  { background: "#251733", ink: "#1b1022", accent: "#4a2f63", mood: "umbral" },
];

function hash(seed: string): number {
  let value = 2166136261;
  for (const char of seed) value = Math.imul(value ^ char.codePointAt(0)!, 16777619);
  return value >>> 0;
}

export function paletteFor(seed: string): ScenePalette {
  return PALETTES[hash(seed) % PALETTES.length];
}
