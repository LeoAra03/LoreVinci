import { el, close } from '../lib/dom.js';
import { $ } from '../lib/dom.js';

export async function onboarding(ctx, { pushBeat, pushMeta }) {
  const done = localStorage.getItem('lv:onboarded');
  if (done) return;
  localStorage.setItem('lv:onboarded', '1');
  pushMeta('Toca una sugerencia o escribe. Tab inserta. El d100 tira con el objetivo a la vista.');
}
