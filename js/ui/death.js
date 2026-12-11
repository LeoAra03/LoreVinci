import { $, el, sheet, close } from '../lib/dom.js';
import { start } from '../app.js';
import { speak } from './tts.js';

export async function play(ev) {
  const black = el('div', { class: 'blackout' });
  document.body.append(black);
  requestAnimationFrame(() => black.classList.add('on'));
  await new Promise((r) => setTimeout(r, 600));

  const stage = $('#stage');
  stage.innerHTML = '';
  stage.append(el('p', { class: 'beat epitaph' },
    ev.epitaph || `${ev.name || 'El que eras'} cae en el turno que nadie esperaba, y el mundo toma nota sin detenerse.`));

  const card = el('div', { class: 'succ' },
    el('h4', {}, 'Sucesor'),
    el('p', { style: 'margin:0 0 8px;font-weight:700' }, ev.heir.name),
    el('p', { class: 'meta', style: 'margin:0 0 6px' }, 'Hereda deudas, no objetos:'),
    el('ul', {}, ...ev.heir.debts.map((d) => el('li', {}, d)))
  );
  stage.append(card);

  for (const line of ev.heir.lines) {
    await new Promise((r) => setTimeout(r, 420));
    stage.append(el('p', { class: 'beat' }, line));
    speak(line, { pitch: 0.95, rate: 0.98 });
  }

  black.classList.remove('on');
  setTimeout(() => black.remove(), 700);

  const body = el('div', {},
    el('p', { class: 'meta' }, 'La partida anterior queda cerrada. El sucesor empieza con lo que se debía.'),
    el('label', { for: 'nw' }, 'Mundo'),
    el('input', { id: 'nw', type: 'text', value: 'mismo' })
  );
  sheet('Herencia', body, [
    { t: 'Continuar como ' + ev.heir.name, p: true, fn: async () => {
      const w = $('#nw').value.trim() || 'mismo';
      close();
      const last = JSON.parse(localStorage.getItem('lv:lastWork') || '"jjk"');
      await start(w === 'mismo' ? last : w);
    } }
  ]);
}
