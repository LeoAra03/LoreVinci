import { $, el } from '../lib/dom.js';

let live = null;

// full=true: el texto final canónico sustituye al stream acumulado (nunca lo duplica).
export function pushBeat(text, hook = false, full = false) {
  const stage = $('#stage');
  if (full) {
    if (live) {
      live.textContent = text;
      if (hook) live.classList.add('hook');
      live = null;
    } else {
      stage.append(el('p', { class: 'beat' + (hook ? ' hook' : '') }, text));
    }
    scroll();
    return;
  }
  if (!live) live = beginLive();
  live.append(text);
  scroll();
}

export function renderStream(text) {
  const stage = $('#stage');
  stage.innerHTML = '';
  live = null;
  for (const p of String(text).split(/\n+/).filter(Boolean)) {
    stage.append(el('p', { class: 'beat' }, p));
  }
  scroll();
}

export function pushMeta(text) {
  $('#stage').append(el('p', { class: 'meta' }, text));
  scroll();
}

export function beginLive() {
  const p = el('p', { class: 'beat' });
  $('#stage').append(p);
  live = p;
  return p;
}

export function endLive() {
  if (live) live.classList.add('hook');
  live = null;
}

function scroll() {
  const s = $('#stage');
  s.scrollTop = s.scrollHeight;
}
