import { $, el } from '../lib/dom.js';
import { submit } from './composer.js';

const LABEL = { safe: 'segura', risky: 'arriesgada', rare: 'rara' };

export function mountSuggestions(send) {
  mountSuggestions.sync = sync;
  sync([
    { k: 'safe', t: 'Mirar alrededor antes de moverte.' },
    { k: 'risky', t: 'Forzar la puerta y entrar ahora.' },
    { k: 'rare', t: 'Decir un nombre que no deberías saber.' }
  ]);
}

function sync(list) {
  const box = $('#sugg');
  box.innerHTML = '';
  for (const s of list) {
    box.append(el('button', {
      'data-k': s.k,
      title: `Sugerencia ${LABEL[s.k] || ''} · Tab para insertar`,
      onclick: () => insert(s.t)
    }, s.t));
  }
}

function insert(text) {
  const ta = $('#composer');
  if (!ta.value.trim()) ta.value = text;
  else ta.value = `${ta.value.replace(/\s*$/, '')} ${text}`;
  ta.focus();
  ta.dispatchEvent(new Event('input'));
}

export { sync, insert };
