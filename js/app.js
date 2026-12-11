import { $, el, sheet, close } from './lib/dom.js';
import { store } from './lib/idb.js';
import { openRun, send, onEvent } from './router-shell.js';
import { mountComposer } from './ui/composer.js';
import { mountSuggestions } from './ui/suggestions.js';
import { mountDials } from './ui/dials.js';
import { mountCodex } from './ui/codex.js';
import { mountDice } from './ui/dice.js';
import { mountDeath } from './ui/death.js';
import { mountVisuals } from './ui/visuals.js';
import { mountA11y } from './ui/a11y.js';
import { renderStream, pushBeat, pushMeta } from './ui/stream.js';
import { onboarding } from './ui/onboarding.js';
import { mountNet } from './ui/net.js';
import { compileBook } from './book.js';
import { exportRun } from './export.js';

let ctx = null;

export async function boot() {
  mountA11y();
  await mountVisuals();
  mountDice(send);
  mountComposer(send);
  mountSuggestions(send);
  mountDials();
  mountCodex();
  mountDeath();
  mountNet();
  mountTop();
  onEvent(handleEvent);
  await landing();
}

function mountTop() {
  $('#bBook').onclick = () => {
    if (!ctx) { pushMeta('Abre un mundo primero para compilar el libro.'); return; }
    bookSheet();
  };
}

async function landing() {
  const idx = await (await fetch('/seeds/_index.json')).json();
  const stage = $('#stage');
  stage.innerHTML = '';
  stage.append(el('h1', { style: 'font-size:19px;margin:.2em 0 .7em' }, 'Elige un mundo'));
  stage.append(el('p', { class: 'meta' }, 'Toca uno. No hace falta cuenta.'));
  for (const w of idx.works) {
    stage.append(el('article', {
      class: 'work',
      tabindex: '0',
      onclick: () => start(w.id),
      onkeydown: (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); start(w.id); } }
    },
      el('h3', {}, w.title),
      el('p', {}, w.blurb),
      el('div', { style: 'margin-top:8px' },
        el('span', { class: 'tag' }, w.genre),
        el('span', { class: 'tag' }, w.dice + ' base'))
    ));
  }
  stage.append(el('p', { class: 'meta', style: 'margin-top:18px' },
    'Se juega sin red. Si cae, sigue en plantilla.'));
}

export async function start(workId) {
  const run = await openRun(workId);
  ctx = { run, workId, turn: run.turn || 0 };
  $('#stage').innerHTML = '';

  // Reanudación: la historia guardada vuelve a escena; si no, la semilla.
  const hist = (await store.all('l0'))
    .filter((m) => m.runId === run.id)
    .sort((a, b) => String(a.k).localeCompare(String(b.k)));
  renderStream(run.seedScene);
  for (const m of hist) {
    if (m.role === 'user') pushMeta(`Tú: ${m.text}`);
    else pushBeat(m.text);
  }

  await onboarding(ctx, { pushBeat, pushMeta });
  await mountVisuals(run);
}

function handleEvent(ev) {
  if (ev.t === 'beat') pushBeat(ev.text, ev.hook, ev.full);
  else if (ev.t === 'meta') pushMeta(ev.text);
  else if (ev.t === 'sugg') mountSuggestions.sync(ev.list);
  else if (ev.t === 'state') {
    if (ev.mood) document.documentElement.dataset.mood = ev.mood;
    mountCodex.sync(ev.npcs);
    mountDice.sync(ev.target);
  } else if (ev.t === 'death') {
    import('./ui/death.js').then((m) => m.play(ev));
  } else if (ev.t === 'done') {
    ctx.turn = ev.turn;
    if (ev.askName && !ctx.run.name) askName();
  }
}

function askName() {
  const body = el('div', {},
    el('label', { for: 'nm' }, '¿Cómo te llamas?'),
    el('input', { id: 'nm', type: 'text', maxlength: '40', placeholder: 'Puedes dejarlo vacío' })
  );
  sheet('Después de jugar, una pregunta', body, [
    { t: 'Seguir', fn: () => { const v = $('#nm').value.trim(); close(); if (v) send({ type: 'name', value: v }); } }
  ]);
}

async function bookSheet() {
  const body = el('div', {},
    el('p', { class: 'meta' }, 'Compila capítulos desde tu partida y exporta el manuscrito con el canon al pie.'),
    el('label', {}, 'Capítulos'), el('input', { id: 'ch', type: 'number', min: '1', max: '40', value: '3' })
  );
  sheet('Modo libro', body, [
    { t: 'Compilar', fn: async () => {
      const n = Math.max(1, Math.min(40, +$('#ch').value || 1));
      close();
      const md = await compileBook(ctx.run.id, n);
      download(`lorevinci-libro-${ctx.run.id}.md`, md);
    } },
    { t: 'Exportar partida', p: true, fn: async () => { close(); const env = await exportRun(ctx.run.id); download(`lorevinci-${ctx.run.id}.json`, JSON.stringify(env, null, 2)); } }
  ]);
}

export function download(name, text) {
  const a = el('a', { href: URL.createObjectURL(new Blob([text], { type: 'text/markdown' })), download: name });
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 4000);
}

export { ctx };
