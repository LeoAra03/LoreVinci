import { store } from './lib/idb.js';
import { route } from './net/router.js';
import { readPrompt } from './net/prompts.js';
import * as canon from './engine/canon.js';

export async function compileBook(runId, chapters = 3) {
  const l0 = (await store.all('l0')).filter((m) => m.runId === runId);
  const facts = await canon.list(runId, 40);
  const sys = await readPrompt('book.compile.md');

  const out = ['# Manuscrito', ''];
  for (let i = 0; i < chapters; i++) {
    const slice = l0.slice(i * 8, i * 8 + 12).map((m) => `${m.role}: ${m.text}`).join('\n');
    let chapter = '';
    try {
      chapter = await route('prose', [
        { role: 'system', content: sys },
        { role: 'user', content: slice }
      ], {});
    } catch {
      chapter = slice;
    }
    out.push(`## Capítulo ${i + 1}`, '', chapter, '');
  }
  out.push('---', '', '## Canon', '');
  for (const f of facts) out.push(`- ${f.fact}`);
  return out.join('\n');
}
