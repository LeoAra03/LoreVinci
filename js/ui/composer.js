import { $ } from '../lib/dom.js';
import { beginLive, endLive } from './stream.js';

let sendFn = null;

export function mountComposer(send) {
  sendFn = send;
  const ta = $('#composer');
  ta.addEventListener('input', () => {
    ta.style.height = 'auto';
    ta.style.height = Math.min(ta.scrollHeight, window.innerHeight * 0.34) + 'px';
  });
  ta.addEventListener('keydown', (e) => {
    if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); submit(); }
  });
  $('#bSend').onclick = submit;
}

async function submit() {
  const ta = $('#composer');
  const text = ta.value.trim();
  if (!text || !sendFn) return;
  ta.value = '';
  ta.style.height = 'auto';
  $('#stage').append(
    Object.assign(document.createElement('p'), { className: 'meta', textContent: `Tú: ${text}` })
  );
  beginLive();
  try { await sendFn({ text }); } finally { endLive(); }
}

export { submit };
