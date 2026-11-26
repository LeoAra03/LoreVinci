import engine from './settings.js';
import { completeSilent } from '../upstream.js';

const SYSTEM = `Extractor de estado de un juego de rol. Devuelve SOLO JSON válido, sin markdown.

Claves (todas opcionales, omite lo que no cambie):
{"hp_delta":0,"conditions_add":[],"conditions_remove":[],"inventory_add":[],"inventory_remove":[],
"location":null,"time_hours":0,"clock_ticks":[{"label":"","delta":0}],
"canon_add":[{"fact":"","scope":"mundo|trama|personaje|objeto","weight":1-5}],
"npc_updates":[{"name":"","disposition_delta":0,"status":"activo|herido|ausente|muerto","secret":""}],
"xp":0,"scene_close":false}

Reglas: hp_delta negativo solo si hubo daño narrado. canon_add solo para hechos nuevos y
verificables. weight 5 = irrenunciable, 1 = anecdótico.`;

export async function extract(userText, assistantText, state) {
  const payload = [
    { role: 'system', content: SYSTEM },
    {
      role: 'user',
      content: [
        `ESTADO PREVIO: hp ${state.pc.hp.cur}/${state.pc.hp.max}, lugar ${state.world.location}, ` +
          `condiciones [${state.pc.conditions.join(', ')}]`,
        `ACCIÓN DEL JUGADOR: ${userText}`,
        `NARRACIÓN: ${assistantText}`,
      ].join('\n\n'),
    },
  ];

  try {
    const raw = await completeSilent(payload, {
      maxTokens: engine.extractMaxTokens,
      temperature: 0.1,
      json: true,
    });
    const parsed = JSON.parse(raw.replace(/^```json\s*|\s*```$/g, '').trim());
    return sanitizePatch(parsed, state);
  } catch {
    return null;
  }
}

function sanitizePatch(patch, state) {
  const out = {};
  if (Number.isFinite(patch.hp_delta)) out.hpDelta = Math.round(patch.hp_delta);
  if (Array.isArray(patch.conditions_add)) out.conditionsAdd = patch.conditions_add.slice(0, 3).map(String);
  if (Array.isArray(patch.conditions_remove)) out.conditionsRemove = patch.conditions_remove.slice(0, 3).map(String);
  if (Array.isArray(patch.inventory_add)) out.inventoryAdd = patch.inventory_add.slice(0, 4).map(String);
  if (Array.isArray(patch.inventory_remove)) out.inventoryRemove = patch.inventory_remove.slice(0, 4).map(String);
  if (typeof patch.location === 'string' && patch.location.trim()) out.location = patch.location.trim();
  if (Number.isFinite(patch.time_hours)) out.timeHours = Math.min(12, Math.max(0, Math.round(patch.time_hours)));
  if (Array.isArray(patch.clock_ticks)) out.clockTicks = patch.clock_ticks.slice(0, 4);
  if (Array.isArray(patch.canon_add)) out.canonAdd = patch.canon_add.slice(0, 3);
  if (Array.isArray(patch.npc_updates)) out.npcUpdates = patch.npc_updates.slice(0, 4);
  if (Number.isFinite(patch.xp)) out.xp = Math.min(20, Math.max(0, Math.round(patch.xp)));
  if (patch.scene_close === true) out.sceneClose = true;
  return out;
}
