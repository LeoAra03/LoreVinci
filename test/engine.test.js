import test from 'node:test';
import assert from 'node:assert/strict';
import { resolve, damageFor, deathSave } from '../src/engine/dice.js';
import { mulberry32 } from '../src/engine/rng.js';
import { addFact, findConflict } from '../src/engine/canon.js';
import { sanitize, blankState } from '../src/engine/state.js';
import { detectRepeats } from '../src/engine/repetition.js';
import { detectWork, isParody } from '../src/engine/ip.js';
import { isPassive } from '../src/engine/consequences.js';

const rng = () => mulberry32(42);

test('las tiradas son reproducibles por semilla', () => {
  const a = resolve({ statValue: 5, difficulty: 15, rng: rng() });
  const b = resolve({ statValue: 5, difficulty: 15, rng: rng() });
  assert.deepEqual(a, b);
});

test('stat alta mejora el objetivo', () => {
  const weak = resolve({ statValue: 2, difficulty: 15, rng: rng() });
  const strong = resolve({ statValue: 9, difficulty: 15, rng: rng() });
  assert.ok(strong.target > weak.target);
});

test('el objetivo nunca sale de 5..95', () => {
  for (const s of [1, 5, 10]) {
    const r = resolve({ statValue: s, difficulty: 40, rng: rng() });
    assert.ok(r.target >= 5 && r.target <= 95);
  }
});

test('una pifia hace más daño que un parcial', () => {
  const r = mulberry32(7);
  assert.ok(damageFor('pifia', r) >= damageFor('parcial', r));
});

test('la tirada de muerte puede fallar', () => {
  const results = Array.from({ length: 40 }, () => deathSave(mulberry32(Math.floor(Math.random() * 1e9))));
  assert.ok(results.some((r) => !r.survived));
});

test('el canon detecta conflicto por solapamiento', () => {
  const state = blankState('s');
  addFact(state, { fact: 'La puerta norte está sellada con hierro', scope: 'mundo', weight: 5 });
  assert.ok(findConflict(state, 'La puerta norte está sellada'));
});

test('el canon ignora hechos demasiado cortos', () => {
  const state = blankState('s');
  assert.equal(addFact(state, { fact: 'corto' }), null);
});

test('sanitize acota stats y hp', () => {
  const state = blankState('s');
  state.pc.stats.cuerpo = 99;
  state.pc.hp.cur = -5;
  state.pc.hp.max = 8;
  sanitize(state);
  assert.equal(state.pc.stats.cuerpo, 10);
  assert.equal(state.pc.hp.cur, 0);
});

test('detecta repeticiones de tres palabras', () => {
  const window = Array.from({ length: 3 }, () => ({ role: 'assistant', content: 'el viento sur levanta polvo' }));
  assert.ok(detectRepeats(window).includes('el viento sur'));
});

test('detecta obras por alias', () => {
  assert.equal(detectWork('quiero jugar en Jujutsu Kaisen'), 'jjk');
  assert.equal(detectWork('un mundo inventado'), null);
  assert.ok(isParody('modo parodia por favor'));
});

test('reconoce turnos pasivos', () => {
  assert.ok(isPassive('...'));
  assert.ok(isPassive('espero'));
  assert.ok(!isPassive('ataco al guardia con la barra'));
});
