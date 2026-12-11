import { $, el, sheet, close } from '../lib/dom.js';
import { add, stats } from '../net/keyring.js';

export function mountNet() {
  $('#bNet').onclick = () => open();
}

async function open() {
  const s = await stats();
  const body = el('div', {},
    el('p', { class: 'meta' }, 'Sin claves se juega en plantilla. Con claves, carril en vivo.'),
    el('label', { for: 'pv' }, 'Proveedor'),
    (() => {
      const sel = el('select', { id: 'pv', class: 'btn', style: 'width:100%' });
      for (const p of ['openrouter', 'openai', 'groq']) sel.append(el('option', { value: p }, p));
      return sel;
    })(),
    el('label', { for: 'kk' }, 'Clave'),
    el('input', { id: 'kk', type: 'password', class: 'btn', style: 'width:100%' }),
    el('label', { for: 'bg' }, 'Presupuesto diario'),
    el('input', { id: 'bg', type: 'number', min: '10', max: '2000', value: '200', class: 'btn', style: 'width:100%' })
  );

  if (s.length) {
    body.append(el('h2', { style: 'margin-top:18px' }, 'Claves'));
    for (const k of s) {
      body.append(el('div', { class: 'meta' }, `${k.provider} · ${k.used}/${k.budget}${k.dead ? ' · muerta' : ''}`));
    }
  }

  sheet('Motor y claves', body, [
    { t: 'Añadir', p: true, fn: async () => {
      const provider = $('#pv').value;
      const key = $('#kk').value.trim();
      const budget = Math.max(10, +$('#bg').value || 200);
      if (!key) return;
      await add({ provider, key, budget });
      close();
      open();
    } },
    { t: 'Cerrar', fn: close }
  ]);
}
