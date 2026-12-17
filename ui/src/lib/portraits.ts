const COLORS = ["#9a5b45", "#4f7580", "#90713b", "#775d83", "#52724f"];
function hash(value: string): number {
  let result = 0;
  for (const char of value) result = (Math.imul(result, 31) + char.codePointAt(0)!) >>> 0;
  return result;
}

/** Retrato vectorial genérico: no consulta servicios ni representa una persona real. */
export function portraitFor(name: string, seed: string): string {
  const color = COLORS[hash(`${seed}:${name}`) % COLORS.length];
  const initials = name.trim().split(/\s+/u).slice(0, 2).map((part) => part[0] ?? "?").join("").toLocaleUpperCase();
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128"><rect width="128" height="128" rx="64" fill="${color}"/><circle cx="64" cy="47" r="23" fill="#f0d6b7"/><path d="M19 119c4-27 22-41 45-41s41 14 45 41" fill="#f0d6b7"/><text x="64" y="116" text-anchor="middle" font-family="sans-serif" font-size="16" fill="#181512">${initials.replace(/[&<>"']/gu, "")}</text></svg>`;
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
}
