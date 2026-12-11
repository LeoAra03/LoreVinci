import { store } from '../lib/idb.js';
import * as state from './state.js';
import * as dice from './dice.js';
import * as canon from './canon.js';
import * as npc from './npc.js';
import * as clocks from './clocks.js';
import * as memory from './memory.js';
import * as pack from './packContext.js';
import * as death from './death.js';
import * as arcs from './arcs.js';
import { measure, needsRegen } from '../antiRepeat.js';
import { route } from '../net/router.js';
import { templateTurn } from '../net/adapters/template.js';
import { readPrompt } from '../net/prompts.js';

const DEFAULT_DIALS = { violence: 3, romance: 2, explicitness: 2, pacing: 3 };

async function dialsFor(run) {
  return (await store.get('meta', `${run.id}:dials`)) || DEFAULT_DIALS;
}

export async function boot({ run }) {
  await clocks.ensure(run.id);
  const cast = await npc.all(run.id);
  if (!cast.length) {
    for (const n of (run.cast || ['Iria', 'Sombra', 'El cobrador'])) await npc.spawn(run.id, n, run.id);
  }
  if (typeof document !== 'undefined') {
    document.documentElement.setAttribute('data-mood', run.mood || 'calma');
  }
  return { ok: true };
}

// Extracción de estado por carril json, con extractor local de respaldo.
// Nunca bloquea el turno: si falla, se marca degradado y se sigue.
async function extractState(run, out, emit) {
  let mood = null;
  try {
    const sys = await readPrompt('state.extract.md');
    const raw = await route('json', [
      { role: 'system', content: sys },
      { role: 'user', content: out.slice(-1600) }
    ], {});
    const j = JSON.parse(raw.slice(raw.indexOf('{'), raw.lastIndexOf('}') + 1));
    for (const f of (j.facts || []).slice(0, 4)) await canon.add(run.id, String(f).slice(0, 160), 1);
    const known = new Set((await npc.all(run.id)).map((x) => x.name));
    for (const n of (j.npcs || []).slice(0, 4)) {
      const nm = String(n?.name || '').slice(0, 40);
      if (nm && !known.has(nm)) await npc.spawn(run.id, nm, run.id);
    }
    if (j.mood && ['calma', 'tension', 'duelo', 'luto', 'asombro'].includes(j.mood)) mood = j.mood;
  } catch {
    if (/muerte|cae muerto|ha muerto|cayó muerto/i.test(out)) await canon.add(run.id, `muerte: se narra una caída en el turno ${run.turn}`, 3);
    if (/debe|deuda|pendiente/i.test(out)) await canon.add(run.id, `deuda: algo quedó pendiente en el turno ${run.turn}`, 2);
    emit({ t: 'meta', text: 'turno degradado: extractor local' });
  }
  return mood;
}

// Digest por carril json con respaldo local (recorte literal).
async function digest(promptPath, input, fallback) {
  try {
    const sys = await readPrompt(promptPath);
    const raw = await route('json', [
      { role: 'system', content: sys },
      { role: 'user', content: input }
    ], {});
    const t = (raw || '').trim();
    if (t) return t.replace(/^["'\s]+|["'\s]+$/g, '');
  } catch { /* degradado a recorte local */ }
  return fallback;
}

export async function turn(payload, emit) {
  const { runId, text, kind } = payload;
  const run = state.assertAlive(await state.loadRun(runId));

  // El nombre se pide después de jugar: nunca genera turno.
  if (payload.type === 'name') {
    await state.patchRun(runId, { name: String(payload.value || '').slice(0, 40) });
    return { ok: true, renamed: true };
  }

  const dials = await dialsFor(run);

  let roll = null;
  let died = false;
  if (kind === 'dice' || run.forceRoll) {
    const failsBefore = run.fails;
    roll = dice.roll(run, `${run.id}:${run.turn}`);
    emit({ t: 'meta', text: `Tirada: ${dice.render(roll)}` });
    dice.adapt(run, roll);
    died = !roll.ok && failsBefore === 2 && run.fails === 0;
    run.forceRoll = false;
  }

  if (text) await memory.pushL0(run.id, { role: 'user', text });

  const ctx = await pack.build(run, dials);
  const system = await readPrompt('roleplay.system.md');
  const exemplar = await readPrompt(`exemplars/${run.workId}.md`).catch(() => '');
  const user = `${ctx}\n\n## ACCIÓN DEL JUGADOR\n${text || '(tirada)'}${roll ? `\nResultado: ${roll.band} (${roll.roll}/${roll.target})` : ''}`;

  const msgs = [
    { role: 'system', content: system },
    { role: 'system', content: exemplar },
    { role: 'user', content: user }
  ];

  let out = '';
  let mode = 'live';

  try {
    out = await route('prose', msgs, {
      onToken: (tk) => { out += tk; emit({ t: 'beat', text: tk, raw: true }); },
      signal: undefined
    });
  } catch {
    mode = 'template';
  }

  if (!out.trim()) {
    out = templateTurn(run, text, roll);
    mode = 'template';
  }

  let m = measure(out, (await memory.l0(run.id)).map((x) => x.text));
  if (mode === 'live' && needsRegen(m)) {
    const regen = await route('prose', msgs, {}).catch(() => '');
    if (regen && measure(regen).score <= m.score) { out = regen; m = measure(regen); }
  }

  emit({ t: 'beat', text: out, full: true, hook: true });
  emit({ t: 'meta', text: `repetición ${m.score} · ${m.words} palabras · carril ${mode}` });
  await memory.pushL0(run.id, { role: 'narrator', text: out });

  run.turn += 1;
  const extractedMood = await extractState(run, out, emit);
  await state.saveRun(run);

  if (await memory.dueL1(run.id, run.turn)) {
    const l1text = await digest('digest.l1.md', out.slice(-1800), out.split(/\n/).slice(0, 2).join(' ').slice(0, 380));
    await memory.pushL1(run.id, l1text);
  }
  if (await memory.dueL2(run.id, run.turn)) {
    const recent = (await memory.l1(run.id)).slice(-3).map((x) => x.text).join(' ');
    await memory.pushL2(run.id, await digest('digest.l2.md', recent.slice(0, 1800), recent.slice(0, 620)));
  }
  if (arcs.isActClose(run.turn)) {
    const facts = await canon.list(run.id, 5);
    const bullets = await digest('digest.l3.md', facts.map((f) => f.fact).join('\n'), facts.map((f) => f.fact.slice(0, 110)));
    await memory.pushL3(run.id, String(bullets).split(/\n|•|- /).map((s) => s.trim()).filter(Boolean).slice(0, 5));
  }

  const moves = await npc.tickOffscreen(run.id);
  for (const mv of moves) emit({ t: 'meta', text: mv });
  if (moves.length) await clocks.advance(run.id, 'rumor', 1);

  if (died) {
    const heir = await death.successor(run);
    const facts = await canon.list(run.id, 5);
    await death.commit(run, heir);
    run.closed = true;
    await state.saveRun(run);
    emit({ t: 'death', heir, name: run.name, epitaph: death.epitaph(run, facts) });
    emit({ t: 'done', turn: run.turn });
    return { ok: true, dead: true };
  }

  const list = await suggest(run, out);
  emit({ t: 'sugg', list });
  emit({ t: 'state', mood: extractedMood || moodFor(out, roll), npcs: await npc.all(run.id), target: dice.difficultyFor(run) });
  emit({ t: 'done', turn: run.turn, askName: run.turn === 3 });
  return { ok: true, turn: run.turn };
}

function moodFor(text, roll) {
  if (roll && !roll.ok) return 'duelo';
  if (/sangre|cuchillo|grito|fuego/i.test(text)) return 'tension';
  if (/silbido|puerto|viento/i.test(text)) return 'calma';
  if (/nunca|olvid|entierro/i.test(text)) return 'luto';
  return 'asombro';
}

export async function suggest(run, last) {
  const fallback = [
    { k: 'safe', t: 'Mirar alrededor antes de moverte.' },
    { k: 'risky', t: 'Forzar la puerta y entrar ahora.' },
    { k: 'rare', t: 'Decir un nombre que no deberías saber.' }
  ];
  try {
    const sys = await readPrompt('suggestions.md');
    const raw = await route('quick', [
      { role: 'system', content: sys },
      { role: 'user', content: last.slice(0, 900) }
    ], {});
    const parsed = JSON.parse(raw.slice(raw.indexOf('['), raw.lastIndexOf(']') + 1));
    if (Array.isArray(parsed) && parsed.length === 3) return parsed;
  } catch { /* sugerencias de respaldo */ }
  return fallback;
}
