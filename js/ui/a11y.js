import { $ } from '../lib/dom.js';

export function mountA11y() {
  const media = matchMedia('(prefers-reduced-motion: reduce)');
  document.documentElement.dataset.motion = media.matches ? 'off' : 'on';
  media.onchange = () => { document.documentElement.dataset.motion = media.matches ? 'off' : 'on'; };

  const saved = localStorage.getItem('lv:scale');
  if (saved) document.documentElement.dataset.scale = saved;

  document.addEventListener('keydown', (e) => {
    if (e.altKey && e.key === 'ArrowUp') {
      const now = +(document.documentElement.dataset.scale || 100);
      const next = Math.min(200, now + 25);
      document.documentElement.dataset.scale = next;
      localStorage.setItem('lv:scale', next);
    }
    if (e.altKey && e.key === 'ArrowDown') {
      const now = +(document.documentElement.dataset.scale || 100);
      const next = Math.max(100, now - 25);
      document.documentElement.dataset.scale = next;
      localStorage.setItem('lv:scale', next);
    }
    // Tab inserta la primera sugerencia solo con el composer enfocado (o sin foco):
    // nunca roba el Tab de la navegación por teclado de la interfaz.
    if (e.key === 'Tab' && !e.shiftKey && !$('#composer').value.trim()) {
      const ta = $('#composer');
      const focus = document.activeElement;
      if (focus === ta || focus === document.body || focus === null) {
        const first = $('#sugg button');
        if (first) { e.preventDefault(); first.click(); }
      }
    }
  });
}
