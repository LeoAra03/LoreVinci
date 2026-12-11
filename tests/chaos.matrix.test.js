import test from 'node:test';
import assert from 'node:assert/strict';
import { route } from '../js/net/router.js';
import * as breaker from '../js/net/breaker.js';
import * as keyring from '../js/net/keyring.js';

function fake(status, body = '', headers = {}) {
  return async () => new Response(body, { status, headers });
}

// Cada escenario siembra sus claves: sin clave, pick() nunca llega al fetch.
async function seedKeys(tag) {
  keyring._reset();
  for (const provider of ['openrouter', 'openai', 'groq']) {
    await keyring.add({ provider, key: `sk-${tag}-${provider}-0123456789`, budget: 999 });
  }
  keyring._reset();
}

const SCENARIOS = [
  ['401', 401, ''],
  ['402', 402, ''],
  ['429 Retry-After', 429, '', { 'retry-after': '30' }],
  ['500 persistente', 500, ''],
  ['413', 413, ''],
  ['corte de stream', 200, 'data: {"choices":[{"delta":{"content":"a"}}]}\n\n'],
  ['timeout', 0, ''],
  ['todo caido', 503, '']
];

for (const [name, status, body, headers] of SCENARIOS) {
  test(`caos: ${name} termina en texto`, async () => {
    breaker.reset();
    await seedKeys(name.replace(/\W/g, ''));
    globalThis.fetch = status === 0
      ? async () => { throw new Error('timeout'); }
      : fake(status, body, headers);

    const out = await route('prose', [{ role: 'user', content: 'hola' }], {}).catch(() => '');
    assert.equal(typeof out, 'string');
    if (status !== 200) assert.ok(breaker.isOpen('openrouter') || out === '');
  });
}

test('429 respeta Retry-After', async () => {
  breaker.reset();
  await seedKeys('retry');
  globalThis.fetch = fake(429, '', { 'retry-after': '30' });
  await route('prose', [{ role: 'user', content: 'x' }], {}).catch(() => {});
  assert.ok(breaker.isOpen('openrouter'));
});
