import engine from './settings.js';
import { makeNpc } from './actors.js';

const HOURS = ['amanecer', 'mañana', 'mediodía', 'tarde', 'atardecer', 'noche', 'madrugada'];

export function phase(hour) {
  if (hour < 6) return HOURS[6];
  if (hour < 9) return HOURS[0];
  if (hour < 12) return HOURS[1];
  if (hour < 15) return HOURS[2];
  if (hour < 19) return HOURS[3];
  if (hour < 22) return HOURS[4];
  return HOURS[5];
}

/** El tiempo corre aunque el jugador se quede quieto. */
export function advanceTime(state, rng) {
  const hours = 1 + Math.floor(rng() * 3);
  state.world.hour += hours;
  while (state.world.hour >= 24) {
    state.world.hour -= 24;
    state.world.day += 1;
  }
  return `${state.world.day} · ${phase(state.world.hour)} (${String(state.world.hour).padStart(2, '0')}:00)`;
}

export function tickClocks(state, amount = engine.clockTickPerTurn) {
  const fired = [];
  for (const clock of state.clocks) {
    clock.value = Math.min(clock.max, clock.value + amount);
    if (clock.value >= clock.max) fired.push(clock);
  }
  return fired;
}

export function addClock(state, { label, max = 6, stakes = '', kind = 'amenaza' }) {
  if (state.clocks.length >= 8) return null;
  const clock = { id: `clk_${Date.now().toString(36)}`, label, value: 0, max, stakes, kind };
  state.clocks.push(clock);
  return clock;
}

export function renderClocks(state) {
  if (!state.clocks.length) return '';
  return state.clocks
    .map((c) => `- ${c.kind.toUpperCase()} ${c.label} [${'■'.repeat(c.value)}${'□'.repeat(c.max - c.value)}] ${c.value}/${c.max}${c.stakes ? ` — al llenarse: ${c.stakes}` : ''}`)
    .join('\n');
}

export function moveTo(state, location, rng) {
  if (!location || location === state.world.location) return null;
  state.world.location = location;
  if (!state.world.visited.includes(location)) state.world.visited.push(location);
  // Poblar el lugar nuevo: nada está vacío.
  const population = 1 + Math.floor(rng() * 2);
  for (let i = 0; i < population; i++) {
    const npc = makeNpc(rng, { location });
    state.npcs.push(npc);
  }
  return location;
}

export function renderWorld(state) {
  return [
    `Lugar: ${state.world.location}`,
    `Momento: día ${state.world.day}, ${phase(state.world.hour)}`,
    state.world.visited.length > 1 ? `Ya conocidos: ${state.world.visited.slice(-6).join(', ')}` : '',
  ].filter(Boolean).join('\n');
}
