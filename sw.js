const V = 'lv-v1';
const SHELL = [
  '/', '/index.html', '/manifest.webmanifest',
  '/css/app.css', '/css/vn.css',
  '/js/boot.js', '/js/app.js', '/js/router-shell.js',
  '/seeds/_index.json'
];
const SEED_CACHE = 'lv-seeds-v1';

self.addEventListener('install', (e) => {
  e.waitUntil(caches.open(V).then((c) => c.addAll(SHELL)).then(() => self.skipWaiting()));
});

self.addEventListener('activate', (e) => {
  e.waitUntil((async () => {
    for (const k of await caches.keys()) {
      if (k !== V && k !== SEED_CACHE) await caches.delete(k);
    }
    await self.clients.claim();
  })());
});

self.addEventListener('fetch', (e) => {
  const req = e.request;
  if (req.method !== 'GET') return;
  const url = new URL(req.url);

  if (url.pathname.startsWith('/seeds/')) {
    e.respondWith((async () => {
      const c = await caches.open(SEED_CACHE);
      const hit = await c.match(req);
      if (hit) return hit;
      try {
        const r = await fetch(req);
        if (r.ok) c.put(req, r.clone());
        return r;
      } catch {
        return new Response('{}', { headers: { 'content-type': 'application/json' } });
      }
    })());
    return;
  }

  if (req.mode === 'navigate') {
    e.respondWith((async () => (await caches.match('/index.html')) || fetch(req))());
    return;
  }

  e.respondWith((async () => {
    const hit = await caches.match(req);
    if (hit) return hit;
    try {
      const r = await fetch(req);
      if (r.ok && url.origin === location.origin) {
        (await caches.open(V)).put(req, r.clone());
      }
      return r;
    } catch {
      return new Response('', { status: 504 });
    }
  })());
});
