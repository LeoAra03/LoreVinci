#!/usr/bin/env node
import { chromium } from 'playwright';
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { extname, join } from 'node:path';

const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json' };

const server = createServer(async (req, res) => {
  try {
    const p = join('dist', req.url === '/' ? 'index.html' : decodeURIComponent(req.url));
    const body = await readFile(p);
    res.writeHead(200, { 'content-type': MIME[extname(p)] || 'application/octet-stream' });
    res.end(body);
  } catch {
    res.writeHead(404).end();
  }
});

await new Promise((r) => server.listen(4173, r));

const browser = await chromium.launch();
const page = await browser.newPage();
await page.goto('http://localhost:4173/');
await page.addScriptTag({ path: 'node_modules/axe-core/axe.min.js' });

const result = await page.evaluate(async () => await axe.run(document));
const critical = result.violations.filter((v) => v.impact === 'critical');

for (const v of result.violations) console.log(`${v.impact} · ${v.id} · ${v.nodes.length}`);
console.log(`críticas: ${critical.length}`);

await browser.close();
server.close();
process.exit(critical.length ? 1 : 0);
