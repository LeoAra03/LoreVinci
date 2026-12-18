import { paletteFor } from "./palette";

const PREFIX = "lorevinci.scene.background.v2:";

export function sceneCacheKey(seed: string): string {
  return `${PREFIX}${seed}`;
}

function hash(seed: string): number {
  let value = 2166136261;
  for (const char of seed) value = Math.imul(value ^ char.codePointAt(0)!, 16777619);
  return value >>> 0;
}

const COMPOSITIONS = [
  (a: string, b: string, ink: string) => `<circle cx="900" cy="190" r="78" fill="${a}" opacity=".78"/><path d="M0 520 220 300 375 430 620 190 865 460 1030 310 1200 455V700H0Z" fill="${ink}" opacity=".56"/><path d="M0 585 245 400 435 525 720 335 960 520 1110 430 1200 470V700H0Z" fill="${b}" opacity=".52"/><path d="M0 626Q250 566 500 626T1000 626T1400 626V700H0Z" fill="${ink}" opacity=".42"/>`,
  (a: string, b: string, ink: string) => `<circle cx="952" cy="156" r="62" fill="${a}" opacity=".7"/><path d="M0 700V430L130 430V700M155 700V330H300V700M330 700V465H470V700M505 700V280H680V700M712 700V390H845V700M875 700V350H1030V700M1060 700V455H1200V700Z" fill="${ink}" opacity=".68"/><g fill="${b}" opacity=".78"><path d="M180 374h25v36h-25zm52 0h25v36h-25zm-52 62h25v36h-25zm52 0h25v36h-25zM550 330h30v44h-30zm58 0h30v44h-30zm-58 70h30v44h-30zm58 0h30v44h-30zm-58 70h30v44h-30zm58 0h30v44h-30zM914 398h25v38h-25zm50 0h25v38h-25zm-50 62h25v38h-25z"/></g>`,
  (a: string, b: string, ink: string) => `<path d="M0 700V380Q120 220 240 380V700M170 700V300Q320 80 470 300V700M390 700V350Q530 170 670 350V700M620 700V270Q790 55 960 270V700M875 700V365Q1030 190 1185 365V700" fill="${ink}" opacity=".64"/><g fill="${b}" opacity=".55"><path d="M0 700V380Q120 220 240 380V700Z"/><path d="M170 700V300Q320 80 470 300V700Z"/><path d="M620 700V270Q790 55 960 270V700Z"/></g><path d="M525 700Q600 560 660 700Z" fill="${a}" opacity=".6"/>`,
  (a: string, b: string, ink: string) => `<path d="M0 450Q160 385 300 455T610 440T920 440T1200 430V700H0Z" fill="${ink}" opacity=".58"/><path d="M0 510Q180 455 350 510T700 500T1050 505T1400 480V700H0Z" fill="${b}" opacity=".58"/><path d="M0 575Q180 545 360 578T720 568T1080 576T1440 548" fill="none" stroke="${a}" stroke-width="5" opacity=".78"/><path d="M0 700V420L130 310 220 455 300 370 380 520V700M900 700V440L1025 300 1130 445 1200 350V700Z" fill="${ink}" opacity=".7"/><circle cx="760" cy="205" r="64" fill="${a}" opacity=".62"/>`,
  (a: string, b: string, ink: string) => `<path d="M0 700V420Q0 120 300 120Q600 120 600 420V700Z" fill="${ink}" opacity=".64"/><path d="M110 700V430Q110 245 300 245Q490 245 490 430V700Z" fill="${b}" opacity=".62"/><path d="M205 700V445Q205 340 300 340Q395 340 395 445V700Z" fill="${a}" opacity=".34"/><g fill="${a}" opacity=".78"><circle cx="790" cy="435" r="18"/><circle cx="955" cy="435" r="18"/><circle cx="1120" cy="435" r="18"/></g><path d="M710 700V590Q955 525 1200 590V700Z" fill="${ink}" opacity=".55"/>`,
  (a: string, b: string, ink: string) => `<circle cx="860" cy="300" r="170" fill="none" stroke="${a}" stroke-width="3" opacity=".62"/><circle cx="860" cy="300" r="115" fill="none" stroke="${b}" stroke-width="2" opacity=".62"/><path d="M0 520Q170 460 340 520T680 520T1020 520T1360 520V700H0Z" fill="${ink}" opacity=".55"/><path d="M0 605Q200 560 400 610T800 600T1200 610T1600 580V700H0Z" fill="${b}" opacity=".33"/><g fill="${a}" opacity=".8"><circle cx="860" cy="130" r="7"/><circle cx="1030" cy="300" r="7"/><circle cx="860" cy="470" r="7"/><circle cx="690" cy="300" r="7"/></g><path d="M160 180l90 50 105-20 80 75M150 220l120 90 125-50" fill="none" stroke="${a}" stroke-width="2" opacity=".48"/>`,
] as const;

/** Fondo ilustrado local: seis composiciones, con paleta y layout estables por escena. */
export function sceneBackground(seed: string): string {
  const key = sceneCacheKey(seed);
  if (typeof localStorage !== "undefined") {
    try {
      const cached = localStorage.getItem(key);
      if (cached) return cached;
    } catch { /* El almacenamiento es una mejora, nunca un requisito de render. */ }
  }

  const palette = paletteFor(seed);
  const compositionIndex = hash(seed) % COMPOSITIONS.length;
  const composition = COMPOSITIONS[compositionIndex];
  const escaped = seed.replace(/[&<>"']/gu, (char) => ({
    "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&apos;",
  })[char] ?? "");
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1200 700" preserveAspectRatio="xMidYMid slice" data-composition="${compositionIndex + 1}"><defs><linearGradient id="sky" x1="0" y1="0" x2="1" y2="1"><stop stop-color="${palette.background}"/><stop offset="1" stop-color="${palette.accent}" stop-opacity=".58"/></linearGradient><radialGradient id="haze"><stop stop-color="${palette.ink}" stop-opacity=".22"/><stop offset="1" stop-color="${palette.background}" stop-opacity="0"/></radialGradient></defs><rect width="1200" height="700" fill="url(#sky)"/><ellipse cx="900" cy="230" rx="430" ry="310" fill="url(#haze)"/>${composition(palette.accent, palette.ink, palette.background)}<title>${escaped}</title></svg>`;
  const result = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
  if (typeof localStorage !== "undefined") {
    try {
      const keys = Object.keys(localStorage).filter((item) => item.startsWith(PREFIX));
      if (keys.length >= 24) localStorage.removeItem(keys[0]);
      localStorage.setItem(key, result);
    } catch { /* Si la cuota se agota, el SVG en memoria sigue visible. */ }
  }
  return result;
}
