import { Atmosphere, applyPalette } from './atmosphere.js';

const session = new URLSearchParams(location.search).get('s') || 'default';
const canvas = document.querySelector('#atmosphere');
const atmosphere = canvas ? new Atmosphere(canvas) : null;

async function refreshVisual(headers) {
  const mood = headers?.get?.('X-Scene-Mood');
  const palette = headers?.get?.('X-Scene-Palette');
  if (palette) {
    const colors = palette.split(',');
    applyPalette(colors);
    atmosphere?.set(colors, mood || 'calma');
  }
  try {
    const res = await fetch(`/v1/scene-visual?session=${encodeURIComponent(session)}`);
    const data = await res.json();
    if (!palette) {
      applyPalette(data.palette);
      atmosphere?.set(data.palette, data.mood);
    }
    // Fondo generado por escena (criterio 192)
    const img = new Image();
    img.onload = () => {
      document.body.style.backgroundImage = `url("${data.imageUrl || img.src}")`;
    };
    img.src = data.imageUrl;
    document.body.classList.add('has-bg');
  } catch { /* mantiene la paleta actual */ }
}

/* Cursor vivo + pausa del fondo al escribir (criterios 161, 190) */
export function bindComposer(input) {
  const box = input.closest('[data-composer]');
  const cursor = box?.querySelector('.cursor');

  input.addEventListener('input', () => {
    cursor?.classList.toggle('is-on', input.value.length > 0);
    atmosphere?.pause(input.value.length > 0);
  });
  input.addEventListener('blur', () => atmosphere?.pause(false));
}

/* Barra de HP animada (184) */
export function setHp(el, cur, max) {
  const fill = el.querySelector('.hp__fill');
  const pct = Math.max(0, Math.min(100, (cur / max) * 100));
  fill.style.width = `${pct}%`;
  fill.dataset.low = pct <= 25 ? '1' : '0';
  fill.dataset.mid = pct > 25 && pct <= 55 ? '1' : '0';
  el.setAttribute('aria-valuenow', cur);
  el.setAttribute('aria-valuemax', max);
  if (pct <= 25) el.classList.add('shake'), setTimeout(() => el.classList.remove('shake'), 200);
}

/* Reloj de amenaza (185) */
export function setClock(el, value, max) {
  el.innerHTML = '';
  for (let i = 0; i < max; i++) {
    const dot = document.createElement('i');
    dot.dataset.on = i < value ? '1' : '0';
    el.appendChild(dot);
  }
  el.dataset.pulse = '1';
  setTimeout(() => (el.dataset.pulse = '0'), 1800);
}

/* Entrada de mensaje con blur-in y reveal por IntersectionObserver (179) */
export function appendMessage(parent, role, text) {
  const node = document.createElement('article');
  node.className = `bubble enter ${role === 'user' ? 'bubble--pc' : ''}`;
  node.innerHTML = text;
  parent.appendChild(node);
  parent.scrollTo({ top: parent.scrollHeight, behavior: 'smooth' });
  return node;
}

const observer = new IntersectionObserver(
  (entries) => entries.forEach((e) => (e.target.dataset.in = e.isIntersecting ? '1' : '0')),
  { threshold: 0.15 },
);
export const observeReveal = (root = document) => root.querySelectorAll('.reveal').forEach((n) => observer.observe(n));

export { refreshVisual, atmosphere };
