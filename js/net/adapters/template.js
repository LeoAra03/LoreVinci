import { rngFrom } from '../../lib/rng.js';

const SENSES = ['huele a sal y a cuerda mojada', 'el aire pesa como antes de una tormenta', 'el suelo cruje con cada paso', 'una lámpara parpadea y no termina de apagarse', 'hay polvo suspendido en la luz'];
const HOOKS = [
  'Algo se mueve detrás de la puerta y no es el viento.',
  'Una voz te llama por un nombre que aún no has dicho.',
  'La marea sube más rápido de lo que debería.',
  'Alguien deja una moneda en el umbral, del lado de dentro.',
  'El reloj se detiene, y luego sigue.'
];
const ACTIONS = [
  'avanzas sin apartar la vista', 'esperas con la mano en el pomo', 'retrocedes medio paso',
  'hablas bajo, para no despertar nada', 'tocas la madera y está tibia'
];

function pick(arr, rng) { return arr[Math.floor(rng() * arr.length)]; }

export function templateTurn(run, text, roll) {
  const rng = rngFrom(`${run.id}:${run.turn}:tpl`);
  const beats = [];
  const n = 6 + Math.floor(rng() * 5);

  beats.push(`El ${pick(['pasillo', 'patio', 'archivo', 'muelle'], rng)} no cambia porque tú lo mires.`);
  beats.push(`${pick(SENSES, rng)[0].toUpperCase()}${pick(SENSES, rng).slice(1)}.`);

  if (roll) {
    beats.push(roll.ok
      ? `La tirada aguanta: ${roll.roll} contra ${roll.target}. El gesto sale limpio y algo cede.`
      : `La tirada falla: ${roll.roll} contra ${roll.target}. El gesto sale torcido y algo se rompe.`);
  }

  if (text) beats.push(`Haces lo que has dicho — ${text.slice(0, 80)} — y el mundo responde con lentitud.`);

  while (beats.length < n) {
    beats.push(`${pick(['Iria', 'El cobrador', 'Una sombra del gremio'], rng)} ${pick(ACTIONS, rng)}, sin prisa.`);
  }

  return beats.join('\n\n') + `\n\n${pick(HOOKS, rng)}`;
}

export async function chat(msgs, { onToken } = {}) {
  const last = msgs[msgs.length - 1]?.content || '';
  const out = templateTurn({ id: 'tpl', turn: Date.now() % 1000 }, last.slice(-90), null);
  if (onToken) for (const p of out.split(/\n\n/)) onToken(p + '\n\n');
  return out;
}
