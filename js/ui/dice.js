import { $ } from '../lib/dom.js';

export function mountDice(send) {
  $('#bDice').onclick = () => send({ kind: 'dice' });
  mountDice.sync = (target) => {
    $('#bDice').title = target ? `Tirada d100 · objetivo ${target}` : 'Tirada d100';
  };
}
