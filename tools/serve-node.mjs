#!/usr/bin/env node
// Servidor estático de respaldo — solo módulos estándar de Node.
// Misma lógica que crates/lv/src/server.rs: SPA fallback, MIME, sin traversal.
// Uso: node tools/serve-node.mjs [--port N] [--root DIR]

import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';

const args = process.argv.slice(2);
const flag = (n) => { const i = args.indexOf(n); return i >= 0 ? args[i + 1] : undefined; };
const PORT = Number(flag('--port') || process.env.PORT || 8080);
const HOST = flag('--host') || '0.0.0.0';
const root = path.resolve(flag('--root') || '.');

const MIME = {
  html: 'text/html; charset=utf-8', js: 'text/javascript; charset=utf-8',
  mjs: 'text/javascript; charset=utf-8', css: 'text/css; charset=utf-8',
  json: 'application/json; charset=utf-8', webmanifest: 'application/manifest+json',
  png: 'image/png', jpg: 'image/jpeg', jpeg: 'image/jpeg', webp: 'image/webp',
  gif: 'image/gif', svg: 'image/svg+xml', ico: 'image/x-icon',
  txt: 'text/plain; charset=utf-8', md: 'text/plain; charset=utf-8',
  wasm: 'application/wasm', woff2: 'font/woff2',
};
const IMMUTABLE = new Set(['png', 'jpg', 'jpeg', 'webp', 'gif', 'svg', 'ico', 'woff2']);

function resolve(urlPath) {
  const p = decodeURIComponent(urlPath.split('?')[0] || '/');
  if (p.includes('\0')) return { status: 403 };
  for (const seg of p.split('/')) {
    if (seg === '..' || seg.includes('\\')) return { status: 403 };
  }
  const rel = p.replace(/^\/+/, '');
  const candidate = path.join(root, rel);
  if (fs.existsSync(candidate) && fs.statSync(candidate).isFile()) return { file: candidate };
  const index = path.join(candidate, 'index.html');
  if (fs.existsSync(candidate) && fs.statSync(candidate).isDirectory() && fs.existsSync(index)) {
    return { file: index };
  }
  const last = p.split('/').pop() || '';
  if (!last.includes('.')) {
    const app = path.join(root, 'index.html');
    if (fs.existsSync(app)) return { file: app };
  }
  return { status: 404 };
}

const server = http.createServer((req, res) => {
  if (req.method !== 'GET' && req.method !== 'HEAD') {
    res.writeHead(405, { 'content-type': 'text/plain; charset=utf-8' });
    return res.end('metodo no permitido');
  }
  let r;
  try {
    r = resolve(req.url || '/');
  } catch {
    r = { status: 400 };
  }
  if (r.status) {
    res.writeHead(r.status, { 'content-type': 'text/plain; charset=utf-8' });
    return res.end(r.status === 404 ? 'no encontrado' : 'prohibido');
  }
  const ext = path.extname(r.file).slice(1).toLowerCase();
  res.writeHead(200, {
    'content-type': MIME[ext] || 'application/octet-stream',
    'cache-control': IMMUTABLE.has(ext) ? 'public, max-age=86400' : 'no-cache',
    'x-content-type-options': 'nosniff',
    'connection': 'close',
  });
  if (req.method === 'HEAD') return res.end();
  fs.createReadStream(r.file).pipe(res);
});

server.listen(PORT, HOST, () => {
  console.log(`LoreVinci listo → http://${HOST}:${PORT}/  (raíz: ${root})`);
  console.log('sin cuenta, sin claves: la primera partida corre en plantilla');
});
