#!/usr/bin/env node
const checks = [];

checks.push(['sw.js existe', await has('sw.js')]);
checks.push(['manifest existe', await has('manifest.webmanifest')]);
checks.push(['index.html sin fuentes bloqueantes', !(await read('index.html')).includes('fonts.googleapis')]);
checks.push(['roleplay.system.md presente', await has('prompts/roleplay.system.md')]);
checks.push(['semillas index', await has('seeds/_index.json')]);

let bad = 0;
for (const [name, ok] of checks) {
  console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}`);
  if (!ok) bad++;
}
process.exit(bad ? 1 : 0);

async function has(p) {
  try { await (await import('node:fs/promises')).stat(p); return true; } catch { return false; }
}
async function read(p) {
  return (await import('node:fs/promises')).readFile(p, 'utf8');
}
