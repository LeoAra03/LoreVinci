import { paletteFor } from "./palette";

const PREFIX = "lorevinci.scene.background.v1:";

export function sceneCacheKey(seed: string): string {
  return `${PREFIX}${seed}`;
}

/** Fondo SVG generado sin red y estable para la misma semilla de escena. */
export function sceneBackground(seed: string): string {
  const key = sceneCacheKey(seed);
  if (typeof localStorage !== "undefined") {
    try {
      const cached = localStorage.getItem(key);
      if (cached) return cached;
    } catch { /* almacenamiento no disponible: generar sin persistir */ }
  }
  const palette = paletteFor(seed);
  const escaped = seed.replace(/[&<>"']/gu, (char) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&apos;" })[char] ?? "");
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 700"><defs><linearGradient id="g" x2="1" y2="1"><stop stop-color="${palette.background}"/><stop offset="1" stop-color="${palette.accent}" stop-opacity=".58"/></linearGradient><radialGradient id="h"><stop stop-color="${palette.ink}" stop-opacity=".24"/><stop offset="1" stop-color="${palette.background}" stop-opacity="0"/></radialGradient></defs><rect width="1200" height="700" fill="url(#g)"/><ellipse cx="890" cy="190" rx="390" ry="260" fill="url(#h)"/><path d="M0 570 Q240 490 470 580 T940 555 T1400 590 V700 H0Z" fill="${palette.background}" opacity=".48"/><title>${escaped}</title></svg>`;
  const result = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  if (typeof localStorage !== "undefined") {
    try {
      // Cache acotada para evitar que una sesión larga llene el almacenamiento.
      const keys = Object.keys(localStorage).filter((item) => item.startsWith(PREFIX));
      if (keys.length >= 24) localStorage.removeItem(keys[0]);
      localStorage.setItem(key, result);
    } catch { /* cuota o política del navegador: fondo sigue funcionando */ }
  }
  return result;
}
