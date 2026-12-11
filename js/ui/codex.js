import { $, el, sheet, close } from '../lib/dom.js';

export function mountCodex() {
  $('#bCodex').onclick = () => open();
  mountCodex.sync = (npcs) => { mountCodex.cache = npcs; };
  mountCodex.cache = [];
}

async function open() {
  const list = mountCodex.cache || [];
  const body = el('div', {});
  if (!list.length) body.append(el('p', { class: 'meta' }, 'Todavía no hay nadie con nombre.'));
  for (const n of list) {
    body.append(el('div', { class: 'npccard' },
      el('div', { class: 'nm' }, `${n.name} ${n.onstage ? '· en escena' : '· fuera'}`),
      el('div', { class: 'tic' }, n.tic),
      el('div', { style: 'font-size:13px;margin-top:6px' }, `${n.register}. Quiere ${n.want}. Teme ${n.fear}.`),
      el('div', { class: 'ag' }, ...n.agenda.map((a, i) => el('div', { style: i < n.step ? 'opacity:.45' : '' }, `→ ${a}`))),
      el('div', { style: 'margin-top:8px' },
        el('button', {
          class: 'btn',
          onclick: async (e) => {
            const { toggle } = await import('../engine/npc.js');
            const updated = await toggle(n.id);
            if (updated) { n.onstage = updated.onstage; e.target.textContent = n.onstage ? 'Sacar de escena' : 'Meter en escena'; }
          }
        }, n.onstage ? 'Sacar de escena' : 'Meter en escena')
      )
    ));
  }
  sheet('Códice', body, [{ t: 'Cerrar', fn: close }]);
}
