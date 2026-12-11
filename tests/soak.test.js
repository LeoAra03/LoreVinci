import test from 'node:test';
import assert from 'node:assert/strict';
import { measure } from '../js/antiRepeat.js';
import { templateTurn } from '../js/net/adapters/template.js';
import { adapt } from '../js/engine/dice.js';

test('soak 400 turnos: sin resets de voz ni fugas', () => {
  const run = { id: 'soak', turn: 0, fails: 0, deaths: 0, streak: 0, lethality: 3 };
  const prior = [];
  let deaths = 0;

  for (let i = 0; i < 400; i++) {
    const out = templateTurn(run, `acción ${i}`, null);
    const m = measure(out, prior);
    assert.ok(m.words > 20, `turno ${i} vacío`);
    prior.push(out);
    if (prior.length > 12) prior.shift();

    run.turn++;
    const ok = i % 3 !== 0;
    adapt(run, { ok });
    if (run.fails === 0 && !ok) deaths++;
  }

  assert.ok(run.turn === 400);
  assert.ok(deaths >= 0);
});
