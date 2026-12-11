#!/usr/bin/env node
import { readdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';

const LIMIT = 350 * 1024;

async function walk(dir, acc = []) {
  for (const e of await readdir(dir, { withFileTypes: true })) {
    const p = join(dir, e.name);
    if (e.isDirectory()) await walk(p, acc);
    else if (/\.(js|css|html)$/.test(e.name)) acc.push(p);
  }
  return acc;
}

const files = await walk('dist');
let total = 0;
for (const f of files) total += gzipSync(await readFile(f)).length;

console.log(`bundle gzip: ${(total / 1024).toFixed(1)} KB / límite ${LIMIT / 1024} KB`);
if (total > LIMIT) { console.error('PRESUPUESTO EXCEDIDO'); process.exit(1); }
