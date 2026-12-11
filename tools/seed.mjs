#!/usr/bin/env node
import { writeFile, mkdir, readFile } from 'node:fs/promises';
import { join } from 'node:path';

const [, , work, key] = process.argv;
if (!work || !key) {
  console.error('uso: node tools/seed.mjs <obra> <clave>');
  process.exit(1);
}

const prompt = await readFile('prompts/scene.boot.md', 'utf8');
const exemplar = await readFile(`prompts/exemplars/${work}.md`, 'utf8').catch(() => '');

const r = await fetch('https://openrouter.ai/api/v1/chat/completions', {
  method: 'POST',
  headers: { 'content-type': 'application/json', authorization: `Bearer ${key}` },
  body: JSON.stringify({
    model: 'meta-llama/llama-3.3-70b-instruct:free',
    messages: [
      { role: 'system', content: 'Eres el Narrador de LoreVinci. Escribes en segunda persona y presente.' },
      { role: 'system', content: exemplar },
      { role: 'user', content: prompt }
    ],
    temperature: 0.9,
    max_tokens: 700
  })
});

if (!r.ok) { console.error(r.status, await r.text()); process.exit(1); }
const scene = (await r.json()).choices[0].message.content.trim();

const dir = join('seeds', work);
await mkdir(dir, { recursive: true });
// La app carga siempre seeds/<obra>/0.json: la semilla regenerada se escribe ahí.
const comp = Math.floor(Math.random() * 6);
await writeFile(join(dir, '0.json'), JSON.stringify({ scene, comp, mood: 'calma', lethality: 3 }, null, 2));
console.log(`semilla escrita: seeds/${work}/0.json`);
