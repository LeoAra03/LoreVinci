import { $ } from '../lib/dom.js';

const COMPS = 6;

export async function mountVisuals(run) {
  const stage = $('#stage');
  if (!$('#vn')) {
    const vn = document.createElement('div');
    vn.id = 'vn';
    vn.innerHTML = '<div class="mood"></div><div class="grain"></div><div class="vig"></div>';
    stage.parentElement.insertBefore(vn, stage);
  }
  const workId = run?.workId || localStorage.getItem('lv:lastWork') || 'jjk';
  localStorage.setItem('lv:lastWork', workId);
  document.documentElement.dataset.mood = run?.mood || 'calma';

  const vn = $('#vn');
  vn.querySelectorAll('.comp').forEach((n) => n.remove());
  const idx = ((run?.comp ?? 0) % COMPS) + 1;
  const c = document.createElement('div');
  c.className = 'comp';
  c.style.backgroundImage = `url("/seeds/${workId}/comp${idx}.jpg")`;
  vn.append(c);
  requestAnimationFrame(() => c.classList.add('on'));
  setTimeout(() => vn.querySelectorAll('.comp:not(:last-child)').forEach((n) => n.remove()), 600);
}

export function setMood(m) {
  document.documentElement.dataset.mood = m;
}
