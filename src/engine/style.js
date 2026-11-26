import engine from './settings.js';

const BANNED = [
  'en un mundo donde', 'sin duda', 'cabe destacar', 'por otro lado',
  'de repente', 'de pronto', 'sin embargo', 'no obstante', 'asimismo',
  'una mezcla de', 'una sensación de', 'se podía sentir',
];

const RHYTHM = {
  alta: 'Frases de 4-10 palabras. Cortes secos. Un solo foco por párrafo.',
  media: 'Frases de 10-18 palabras. Alterna con alguna muy corta.',
  baja: 'Frases de 14-24 palabras, con espacio para el detalle sensorial.',
};

export function styleBlock(state, { passive, degree } = {}) {
  const tension = state.scene?.tension ?? (degree === 'pifia' ? 3 : 1);
  const level = tension >= 3 ? 'alta' : tension === 2 ? 'media' : 'baja';

  const lines = [
    `POV: ${engine.pov} persona, presente.`,
    `Ritmo: ${RHYTHM[level]}`,
    `Extensión: ${passive ? Math.round(engine.targetWords * 0.7) : engine.targetWords} palabras.`,
    'Un detalle sensorial dominante. Máximo tres detalles nuevos.',
    'Sin listas. Sin repetir el mensaje del jugador. Cierra con un gancho concreto.',
  ];

  if (engine.antiMeta) {
    lines.push('Prohibido nombrar reglas, tiradas o al motor. Prohibido hablar de "turnos".');
  }
  if (degree === 'critico') lines.push('El crítico abre una opción que no existía antes de la tirada.');
  if (degree === 'pifia') lines.push('La pifia deja una complicación que sobrevivirá a esta escena.');

  return lines.join('\n');
}

/** Frases vetadas: fijas + repeticiones detectadas. */
export function bannedBlock(repeats = []) {
  const all = [...BANNED, ...repeats].slice(0, 24);
  return `EVITAR: ${all.join(' · ')}`;
}

export function seedBanned() {
  return BANNED;
}
