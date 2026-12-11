#!/usr/bin/env node
import { writeFile } from 'node:fs/promises';

const PROVIDERS = {
  'mail.gw': 'https://api.mail.gw',
  'mail.tm': 'https://api.mail.tm',
  '1secmail': 'https://www.1secmail.com/api/v1/'
};

const WAIT = [20000, 60000];

function sleep(ms) { return new Promise((r) => setTimeout(r, ms)); }

async function domain() {
  const r = await fetch('https://api.mail.gw/domains');
  if (!r.ok) throw new Error('dominios');
  const d = await r.json();
  return d['hydra:member'][0].domain;
}

async function create(dom) {
  const address = `lv${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}@${dom}`;
  const password = crypto.randomUUID();
  const r = await fetch('https://api.mail.gw/accounts', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ address, password })
  });
  if (!r.ok) throw new Error('cuenta');
  return { address, password };
}

const n = Math.max(1, +(process.argv[2] || 1));
const out = [];

for (let i = 0; i < n; i++) {
  try {
    const dom = await domain();
    const acc = await create(dom);
    out.push(acc);
    console.log(`[${i + 1}/${n}] ${acc.address}`);
  } catch (e) {
    console.error(`[${i + 1}/${n}] fallo: ${e.message}`);
  }
  await sleep(WAIT[0] + Math.random() * (WAIT[1] - WAIT[0]));
}

await writeFile('keys.pending.json', JSON.stringify(out, null, 2));
console.log(`guardadas ${out.length} cuentas en keys.pending.json`);
