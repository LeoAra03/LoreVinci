#!/usr/bin/env node
import { cp, mkdir, rm, readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';

await rm('dist', { recursive: true, force: true });
await mkdir('dist', { recursive: true });

for (const d of ['css', 'js', 'prompts', 'seeds', 'icons']) await cp(d, join('dist', d), { recursive: true });
for (const f of ['index.html', 'sw.js', 'manifest.webmanifest']) await cp(f, join('dist', f));

async function walk(dir, acc = []) {
  for (const e of await readdir(dir, { withFileTypes: true })) {
    const p = join(dir, e.name);
    if (e.isDirectory()) await walk(p, acc);
    else acc.push(p);
  }
  return acc;
}

const files = await walk('dist');
let raw = 0, gz = 0;
for (const f of files) {
  const b = await readFile(f);
  raw += b.length;
  gz += gzipSync(b).length;
}
console.log(`build: ${files.length} archivos · ${(raw / 1024).toFixed(1)} KB · ${(gz / 1024).toFixed(1)} KB gzip`);
