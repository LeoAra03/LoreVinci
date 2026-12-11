import { boot } from './app.js';

if ('serviceWorker' in navigator) {
  window.addEventListener('load', () => {
    navigator.serviceWorker.register('/sw.js').catch(() => {});
  });
}

boot().catch((e) => {
  document.getElementById('stage').innerHTML =
    '<p class="meta">No se pudo arrancar. Recarga la página.</p>';
  console.error(e);
});
