import engine from './settings.js';
import { hashSeed } from './rng.js';

const norm = (s) => s.toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '').replace(/[^a-z0-9 ]/g, '').trim();
const STOP = new Set(['de', 'la', 'el', 'los', 'las', 'un', 'una', 'que', 'en', 'con', 'por', 'para', 'del', 'al', 'es', 'su', 'sus', 'se']);

function tokens(text) {
  return new Set(norm(text).split(/\s+/).filter((w) => w.length > 2 && !STOP.has(w)));
}

function overlap(a, b) {
  const A = tokens(a);
  const B = tokens(b);
  if (!A.size || !B.size) return 0;
  let hits = 0;
  for (const t of A) if (B.has(t)) hits++;
  return hits / Math.min(A.size, B.size);
}

/** Detecta un hecho ya registrado que el nuevo podría contradecir. */
export function findConflict(state, fact) {
  let best = null;
  let bestScore = 0;
  for (const c of state.canon) {
    const score = overlap(c.fact, fact);
    if (score > bestScore && score >= 0.6) {
      best = c;
      bestScore = score;
    }
  }
  return best;
}

export function addFact(state, { fact, scope = 'trama', weight = 3, supersedes = null }) {
  const clean = String(fact).trim();
  if (clean.length < 8) return null;

  const conflict = supersedes ? null : findConflict(state, clean);
  const entry = {
    id: `c_${hashSeed(clean, String(state.canon.length))}`,
    fact: clean.slice(0, 300),
    scope,
    weight,
    supersedes: supersedes || conflict?.id || null,
    at: new Date().toISOString(),
  };

  if (entry.supersedes) {
    state.canon = state.canon.filter((c) => c.id !== entry.supersedes);
  }
  state.canon.push(entry);
  return entry;
}

/** Bloque compacto para el prompt: lo pesado y lo reciente, con tope. */
export function renderCanon(state) {
  const ranked = [...state.canon]
    .sort((a, b) => b.weight - a.weight || b.at.localeCompare(a.at))
    .slice(0, engine.canonMaxInjected)
    .filter((c) => c.weight >= engine.canonMinWeight);

  if (!ranked.length) return '';
  return ranked
    .map((c) => `- [${c.scope}/${c.weight}] ${c.fact}`)
    .join('\n');
}
