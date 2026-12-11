import { store } from '../lib/idb.js';
import { rngFrom } from '../lib/rng.js';

const REGISTERS = ['seco y cortante', 'cálido y evasivo', 'culto y burlón', 'infantil y cruel', 'formal y agotado', 'grandilocuente'];
const TICS = ['golpea la mesa al pensar', 'nunca mira a los ojos', 'repite la última palabra del otro', 'se ríe antes de hablar', 'cuenta monedas mientras escucha', 'limpia algo que ya está limpio'];
const WANTS = ['ascender', 'recuperar un nombre', 'salir del barrio', 'vengarse sin mancharse', 'proteger a alguien que no lo merece', 'ser recordado'];
const FEARS = ['la intemperie', 'el silencio de su casa', 'que le vean la mano', 'el agua', 'su propio hermano', 'quedarse quieto'];
const SECRETS = ['falsificó su firma', 'mató a un maestro', 'debe dinero a la casa', 'espió para el otro bando', 'tiene un hijo escondido', 'vendió el mapa'];

function pick(arr, rng) { return arr[Math.floor(rng() * arr.length)]; }

export async function spawn(runId, name, seedStr) {
  const rng = rngFrom(`${runId}:${name}:${seedStr ?? ''}`);
  const npc = {
    id: `${runId}:${name}`,
    runId, name,
    register: pick(REGISTERS, rng),
    tic: pick(TICS, rng),
    want: pick(WANTS, rng),
    fear: pick(FEARS, rng),
    secret: pick(SECRETS, rng),
    voice: { pitch: 0.7 + rng() * 0.6, rate: 0.85 + rng() * 0.4 },
    onstage: true,
    agenda: [
      `buscar ${pick(['permiso', 'una deuda', 'un testigo'], rng)}`,
      `cerrar el trato con ${pick(['el gremio', 'la casa rival', 'un forastero'], rng)}`,
      `cobrarse lo del ${pick(['puerto', 'archivo', 'patio'], rng)}`
    ],
    step: 0,
    at: Date.now()
  };
  await store.set('npc', npc.id, npc);
  return npc;
}

export async function all(runId) {
  return (await store.all('npc')).filter((n) => n.runId === runId);
}

export async function onstage(runId) {
  return (await all(runId)).filter((n) => n.onstage);
}

export async function toggle(id) {
  const n = await store.get('npc', id);
  if (!n) return null;
  n.onstage = !n.onstage;
  await store.set('npc', id, n);
  return n;
}

export async function tickOffscreen(runId) {
  const list = (await all(runId)).filter((n) => !n.onstage);
  const moves = [];
  for (const n of list) {
    n.step = Math.min(2, n.step + 1);
    await store.set('npc', n.id, n);
    moves.push(`${n.name} avanza su agenda: ${n.agenda[n.step]}.`);
  }
  return moves;
}

export function render(list) {
  return list.map((n) =>
    `## ${n.name}\nRegistro: ${n.register}\nTic: ${n.tic}\nDeseo: ${n.want}\nMiedo: ${n.fear}\nAgenda: ${n.agenda.join(' → ')}`
  ).join('\n\n');
}
