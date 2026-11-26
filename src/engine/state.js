import engine from './settings.js';
import { hashSeed } from './rng.js';

const STAT_KEYS = ['cuerpo', 'mente', 'social', 'suerte'];

export function blankState(sessionId) {
  return {
    version: 1,
    seed: hashSeed(sessionId, engine.seedSalt),
    turn: 0,
    mode: 'setup',
    deaths: 0,
    workKey: null,
    pc: {
      name: '',
      concept: '',
      stats: { cuerpo: 5, mente: 5, social: 5, suerte: 5 },
      hp: { cur: 10, max: 10 },
      conditions: [],
      inventory: [],
      traits: [],
      voice: {},
      deathSaves: 0,
      xp: 0,
    },
    world: { day: 1, hour: 8, location: 'inicio', visited: [], flags: {} },
    clocks: [],
    npcs: [],
    canon: [],
    arcs: { act: 1, beat: 0, sceneIndex: 0, foreshadowing: [], twists: [], milestones: [] },
    scene: null,
    stats: { passiveTurns: 0, crits: 0, botches: 0, lastDegree: null },
  };
}

export function ensureState(session) {
  if (!session.engine) session.engine = blankState(session.id);
  return session.engine;
}

const int = (v, lo, hi, fb) => {
  const n = Math.round(Number(v));
  return Number.isFinite(n) ? Math.min(hi, Math.max(lo, n)) : fb;
};

/** Sanea lo que llega del extractor: nunca confiar en el modelo. */
export function sanitize(state) {
  const pc = state.pc;
  for (const key of STAT_KEYS) pc.stats[key] = int(pc.stats[key], 1, 10, 5);
  pc.hp.max = int(pc.hp.max, 1, 99, 10);
  pc.hp.cur = int(pc.hp.cur, 0, pc.hp.max, pc.hp.max);
  pc.deathSaves = int(pc.deathSaves, 0, 99, 0);
  pc.conditions = (pc.conditions || []).slice(0, 12).map(String);
  pc.inventory = (pc.inventory || []).slice(0, 40).map(String);
  pc.traits = (pc.traits || []).slice(0, 12).map(String);

  state.clocks = (state.clocks || []).slice(0, 8).map((c, i) => ({
    id: c.id || `clock_${i}`,
    label: String(c.label || 'presión'),
    value: int(c.value, 0, int(c.max, 1, 12, 6), 0),
    max: int(c.max, 1, 12, 6),
    stakes: String(c.stakes || ''),
    kind: c.kind === 'oportunidad' ? 'oportunidad' : 'amenaza',
  }));

  state.npcs = (state.npcs || []).slice(0, 30).map((n, i) => ({
    id: n.id || `npc_${i}`,
    name: String(n.name || `Figura ${i + 1}`),
    role: String(n.role || ''),
    location: String(n.location || state.world.location),
    goals: (n.goals || []).slice(0, 3).map(String),
    fear: String(n.fear || ''),
    secret: String(n.secret || ''),
    disposition: int(n.disposition, -3, 3, 0),
    voice: {
      register: String(n.voice?.register || 'neutro'),
      tic: String(n.voice?.tic || ''),
      taboo: String(n.voice?.taboo || ''),
    },
    status: ['activo', 'herido', 'ausente', 'muerto'].includes(n.status) ? n.status : 'activo',
  }));

  state.canon = (state.canon || []).slice(-200).map((c, i) => ({
    id: c.id || `c_${Date.now()}_${i}`,
    fact: String(c.fact || '').slice(0, 300),
    scope: ['mundo', 'trama', 'personaje', 'objeto'].includes(c.scope) ? c.scope : 'trama',
    weight: int(c.weight, 1, 5, 3),
    supersedes: c.supersedes || null,
    at: c.at || new Date().toISOString(),
  }));

  return state;
}
