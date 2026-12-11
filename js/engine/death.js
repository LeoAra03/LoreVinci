import * as canon from './canon.js';
import * as npc from './npc.js';

export async function successor(run) {
  const debts = await canon.debts(run.id);
  const dead = await canon.dead(run.id);
  const cast = await npc.all(run.id);
  const heir = cast[(cast.length + run.deaths) % Math.max(1, cast.length)]?.name
    || ['una hermana del gremio', 'un aprendiz con su firma', 'la hija del puerto'][run.deaths % 3];

  return {
    name: heir,
    debts: debts.length ? debts.map((d) => d.fact.replace(/^deuda:\s*/i, '')) : ['la deuda del nombre que no llegó a pagar'],
    dead: dead.map((d) => d.fact.replace(/^muerte:\s*/i, '')),
    lines: [
      `El nombre de ${run.name || 'quien cayó'} sigue en las listas, tachado pero legible.`,
      `Lo que hereda ${heir} no es la espada: es a quién se la debían.`,
      'El mundo no se detiene, y eso es lo que más duele.'
    ]
  };
}

// Epílogo obligatorio: 110–130 palabras, en pasado, sin excepciones.
export function epitaph(run, facts = []) {
  const name = run.name || 'el que llegó sin nombre';
  const trim = (f) => String(f.fact ?? f).replace(/\.$/, '').split(/\s+/).slice(0, 5).join(' ');
  const rem = facts.slice(0, 2).map(trim).filter(Boolean);
  const tail = rem.length >= 2
    ? `Quedaron dos anotaciones: ${rem[0].toLowerCase()}; ${rem[1].toLowerCase()}.`
    : rem.length === 1
      ? `Quedó una anotación: ${rem[0].toLowerCase()}.`
      : 'El mundo no anotó nada más.';
  return (
    `Así terminó la parte de la historia que le tocó a ${name}. Aguantó ${run.turn} turnos —cada uno escrito con la mano del jugador— y no todos fueron amables. ` +
    `Hubo un momento, al final, en que la suerte ya no se pidió: se comprobó, y falló tres veces seguidas. ` +
    `Nadie tuvo que estar allí para verlo: el mundo lo contó solo. ` +
    `Lo que dejó no fue un inventario: fue una lista de nombres, de promesas hechas a la luz y de cosas que no se devolvieron. ` +
    `Las paredes del mundo guardaron su nombre tachado pero legible, y el reloj que le quedaba siguió corriendo sin él. ` +
    tail
  );
}

export async function commit(run, heir) {
  await canon.add(run.id, `muerte: ${run.name || 'el jugador'} cae en el turno ${run.turn}`, 3);
  for (const d of heir.debts) await canon.add(run.id, `deuda: ${d}`, 2);
  return run;
}
