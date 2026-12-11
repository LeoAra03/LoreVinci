import { $, el, sheet, close } from '../lib/dom.js';
import { store } from '../lib/idb.js';

const DEF = { violence: 3, romance: 2, explicitness: 2, pacing: 3 };
const NAMES = { violence: 'Violencia', romance: 'Romance', explicitness: 'Explicitud', pacing: 'Ritmo' };

export function mountDials() {
  $('#bDials').onclick = () => open();
}

async function open() {
  const run = (await store.all('run')).find((r) => !r.closed);
  const id = run?.id || 'global';
  const cur = (await store.get('meta', `${id}:dials`)) || DEF;

  const body = el('div', {});
  for (const k of Object.keys(DEF)) {
    body.append(el('label', { for: `d-${k}` }, `${NAMES[k]} — ${cur[k]}`));
    const r = el('input', { id: `d-${k}`, type: 'range', min: '1', max: '5', value: String(cur[k]) });
    r.oninput = () => { body.querySelector(`label[for="d-${k}"]`).textContent = `${NAMES[k]} — ${r.value}`; };
    body.append(r);
  }
  body.append(el('p', { class: 'meta', style: 'margin-top:14px' }, 'Se inyectan como una sola línea corta. No ensucian la prosa.'));

  sheet('Diales', body, [
    { t: 'Guardar', p: true, fn: async () => {
      const next = {};
      for (const k of Object.keys(DEF)) next[k] = +$(`#d-${k}`).value;
      await store.set('meta', `${id}:dials`, next);
      close();
    } }
  ]);
}
