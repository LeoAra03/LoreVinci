import test from 'node:test';
import assert from 'node:assert/strict';
import { d100, rngFrom } from '../js/lib/rng.js';
import { band, difficultyFor, roll, adapt } from '../js/engine/dice.js';
import { measure } from '../js/antiRepeat.js';
import { actFor, isActClose } from '../js/engine/arcs.js';

test('d100 determinista y en rango', () => {
  const a = d100('x');
  assert.equal(a, d100('x'));
  for (let i = 0; i < 500; i++) { const v = d100(`s${i}`); assert.ok(v >= 1 && v <= 100); }
});

test('bandas', () => {
  assert.equal(band(1), 'pifia');
  assert.equal(band(100), 'crítico');
  assert.equal(band(55), 'éxito parcial');
});

test('objetivo baja con letalidad (mundo más letal, tirada más dura)', () => {
  assert.ok(difficultyFor({ lethality: 5 }) < difficultyFor({ lethality: 1 }));
  assert.ok(difficultyFor({ lethality: 99 }) >= 5);
  assert.ok(difficultyFor({ lethality: -5 }) <= 95);
});

test('tres fallos matan y dos muertes bajan letalidad', () => {
  const run = { lethality: 3, fails: 0, deaths: 0, streak: 0 };
  for (let i = 0; i < 3; i++) adapt(run, { ok: false });
  assert.equal(run.deaths, 1);
  adapt(run, { ok: false }); adapt(run, { ok: false }); adapt(run, { ok: false });
  assert.equal(run.lethality, 2);
});

test('cinco éxitos suben letalidad', () => {
  const run = { lethality: 3, fails: 0, deaths: 0, streak: 0 };
  for (let i = 0; i < 5; i++) adapt(run, { ok: true });
  assert.equal(run.lethality, 4);
});

test('antirepetición detecta meta y abreviaturas', () => {
  assert.ok(measure('Como IA, esto sigue. ¿Continúo?').violations.includes('meta'));
  assert.ok(measure('Corto.').violations.some((v) => v.startsWith('corto')));
});

test('antirepetición detecta aperturas duplicadas', () => {
  const t = ['El pasillo huele.', 'El pasillo huele otra vez.', 'El pasillo huele aún.'].join('\n');
  assert.ok(measure(t).dupOpenings > 1);
});

test('actos de cinco', () => {
  assert.equal(actFor(0), 0);
  assert.equal(actFor(120), 4);
  assert.ok(isActClose(24));
});

test('rng reproducible por semilla', () => {
  const a = rngFrom('abc'), b = rngFrom('abc');
  for (let i = 0; i < 10; i++) assert.equal(a(), b());
});
