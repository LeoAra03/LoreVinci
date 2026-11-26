import { pick } from './rng.js';

export const TABLES = {
  complicacion: [
    'alguien te reconoce y no debería', 'se rompe algo que sostiene el lugar',
    'llega quien menos quieres ver', 'el precio sube justo ahora',
    'un rumor falso se propaga', 'se corta la salida habitual',
    'un objeto querido queda expuesto', 'el clima empeora de golpe',
    'una autoridad reclama papeleo', 'te ofrecen ayuda con condiciones',
  ],
  encuentro: [
    'un chico que reparte y lo ve todo', 'un borracho con información',
    'un perro que sigue y no ladra', 'una pareja discutiendo',
    'un vendedor ambulante insistente', 'una patrulla aburrida',
    'alguien que espera desde antes', 'un mensajero con prisa',
  ],
  botin: [
    'una llave sin etiqueta', 'un billete arrugado', 'una nota a medio escribir',
    'una herramienta buena', 'un mapa parcial', 'una insignia',
    'un mechero casi vacío', 'una foto reciente',
  ],
  giro: [
    'lo que parecía testigo era cómplice', 'el lugar cambia de dueño',
    'la deuda se cobra hoy', 'el aliado pide algo imposible',
    'el objetivo se mueve', 'aparece una segunda facción',
    'la regla que creías fija se dobla', 'alguien ofrece un trato mejor',
  ],
};

export function rollTable(rng, name) {
  const table = TABLES[name];
  return table ? pick(rng, table) : null;
}
