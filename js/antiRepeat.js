export function normalize(text) {
  return text.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '');
}

function tokens(text) {
  return normalize(text).replace(/[^a-z0-9áéíóúñ\s]/g, ' ').split(/\s+/).filter(Boolean);
}

// La firma de apertura son las primeras palabras LITERALES del párrafo:
// dos párrafos que empiezan igual son repetición aunque continúen distinto.
export function openings(text) {
  return text.split(/\n+/).map((p) => tokens(p).slice(0, 3).join(' ')).filter(Boolean);
}

export function trigrams(text) {
  const t = tokens(text);
  const out = new Set();
  for (let i = 0; i < t.length - 2; i++) out.add(`${t[i]} ${t[i + 1]} ${t[i + 2]}`);
  return out;
}

export function rhetorical(text) {
  return (text.match(/[^.!?]*\?/g) || []).length;
}

export function measure(text, prior = []) {
  const o = openings(text);
  const dupOpenings = o.filter((x, i) => o.indexOf(x) !== i).length
    + o.filter((x) => prior.some((p) => openings(p).includes(x))).length;

  const mine = trigrams(text);
  let dupTri = 0;
  for (const g of mine) if (prior.some((p) => trigrams(p).has(g))) dupTri += 1;

  const questions = rhetorical(text);
  const words = tokens(text).length;

  const violations = [];
  if (dupOpenings > 1) violations.push(`aperturas duplicadas: ${dupOpenings}`);
  if (dupTri > Math.max(6, mine.size * 0.18)) violations.push(`trigramas reciclados: ${dupTri}`);
  if (questions > 2) violations.push(`preguntas retóricas: ${questions}`);
  if (words < 180) violations.push(`corto: ${words}`);
  if (words > 260) violations.push(`largo: ${words}`);
  if (/\b(como IA|como modelo|¿quieres que continúe|¿continúo\?)/i.test(text)) violations.push('meta');

  return { score: dupOpenings + dupTri + questions * 2, violations, words, dupOpenings, dupTri, questions };
}

export function needsRegen(m) {
  return m.violations.length > 0;
}
