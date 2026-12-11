#!/usr/bin/env node
import { readFile, writeFile } from 'node:fs/promises';

const key = process.argv[2];
const file = 'keyring.json';

async function probe(k) {
  const r = await fetch('https://openrouter.ai/api/v1/chat/completions', {
    method: 'POST',
    headers: { 'content-type': 'application/json', authorization: `Bearer ${k}` },
    body: JSON.stringify({ model: 'meta-llama/llama-3.3-70b-instruct:free', messages: [{ role: 'user', content: 'ok' }], max_tokens: 1 })
  });
  return r.ok;
}

const keys = JSON.parse(await readFile(file, 'utf8'));
const alive = [];
for (const k of keys) {
  const ok = await probe(k).catch(() => false);
  console.log(`${ok ? 'viva ' : 'muerta'} ${k.slice(0, 12)}…`);
  if (ok) alive.push(k);
}
await writeFile(file, JSON.stringify(alive, null, 2));
console.log(`quedan ${alive.length}/${keys.length}`);
