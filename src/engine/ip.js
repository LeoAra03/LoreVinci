import { pick } from './rng.js';

const PROFILES = {
  jjk: {
    name: 'Jujutsu Kaisen',
    aliases: [/jujutsu|jjk|gojo|sukuna|yuji itadori|maldici[oó]n/i],
    power: 'energía maldita, dominios, votos vinculantes, técnica heredada',
    scale: 'urbano, letal, cuerpos que se rompen',
    tone: 'horror cotidiano con humor seco',
    signatures: ['dominios con reglas', 'votos con precio', 'maldiciones nacidas del miedo humano'],
    cliches: ['el más fuerte', 'expansión de dominio anunciada', 'sello'],
    parody: ['nadie explica su técnica y todos la entienden', 'los cadáveres son trámite administrativo'],
    palette: ['#0b0a12', '#2a1030', '#7b2ff7', '#f107a3', '#e8e3f0'],
    bg: 'santuario urbano nocturno, velas flotantes, tinta maldita, niebla violeta',
    names: 'japonés, apellido primero',
  },
  dbz: {
    name: 'Dragon Ball',
    aliases: [/dragon ball|dbz|goku|vegeta|saiyan|kamehameha|freezer/i],
    power: 'ki, transformaciones, zenkai, fusión',
    scale: 'planetario, gritos y cráteres',
    tone: 'aventura marcial con pausas cómicas',
    signatures: ['torneo', 'transformación por ira', 'enemigo que se hace aliado'],
    cliches: ['el poder se mide en gritos', 'el rival espera a que termines'],
    parody: ['cada power-up dura tres capítulos de relleno', 'la ropa se rompe pero nunca el pantalón'],
    palette: ['#0a1224', '#123a6b', '#f5a623', '#e8412c', '#eaf2ff'],
    bg: 'páramo rocoso al atardecer, polvo dorado, aura temblorosa',
    names: 'silábico contundente',
  },
  seiya: {
    name: 'Saint Seiya',
    aliases: [/saint seiya|caballeros del zodiaco|seiya|saga de (aries|geminis)|armadura dorada/i],
    power: 'cosmos, armaduras, séptimo sentido',
    scale: 'mitológico, sacrificio constante',
    tone: 'épica melodramática',
    signatures: ['armadura que se rompe', 'sacrificio por los demás', 'golpe que se repite hasta vencer'],
    cliches: ['el mismo ataque no funciona dos veces', 'sangre como combustible'],
    parody: ['todos gritan el nombre del ataque antes de fallar', 'la armadura pesa más que la trama'],
    palette: ['#0a0a14', '#1c2b5a', '#c9a227', '#b3122f', '#f2ead8'],
    bg: 'santuario griego en ruinas, constelaciones visibles, polvo de mármol',
    names: 'griego y latino',
  },
  digimon: {
    name: 'Digimon',
    aliases: [/digimon|digievoluci|agumon|gabumon|digimundo/i],
    power: 'digievolución, lazos, datos',
    scale: 'digital con consecuencias físicas',
    tone: 'infantil que se vuelve serio',
    signatures: ['evolución por vínculo', 'mundo digital con reglas propias', 'compañero que crece'],
    cliches: ['la evolución llega en el peor momento', 'el mundo real se distorsiona'],
    parody: ['el compañero come en los momentos menos oportunos', 'la evolución tiene nombres cada vez más largos'],
    palette: ['#06131a', '#0e4a5c', '#39d3a8', '#ffd166', '#e6fbf4'],
    bg: 'ciudad digital con glitches, cables suspendidos, lluvia de píxeles',
    names: 'compuesto con sufijo -mon',
  },
  pokemon: {
    name: 'Pokémon',
    aliases: [/pok[eé]mon|pikachu|entrenador|gimnasio|medalla|pok[eé]ball/i],
    power: 'tipos, movimientos, equipo, evolución',
    scale: 'viaje, pueblo a pueblo',
    tone: 'aventura luminosa con picos de riesgo',
    signatures: ['gimnasios', 'capturas', 'equipo como familia'],
    cliches: ['el rival presumido', 'la medalla como prueba'],
    parody: ['nadie va al hospital tras un impacto eléctrico', 'el equipo cabe en el bolsillo'],
    palette: ['#0d1a12', '#1d6b3a', '#f2c230', '#e8543f', '#f7fbf3'],
    bg: 'ruta rural al amanecer, hierba alta, luz cálida, nubes bajas',
    names: 'onomatopéyico',
  },
  bleach: {
    name: 'Bleach',
    aliases: [/bleach|ichigo|shinigami|zanpakutou|hollow|soul reaper/i],
    power: 'reiatsu, zanpakutou, liberación, bankai',
    scale: 'espiritual, duelos formales',
    tone: 'estilizado, frío, con honor',
    signatures: ['duelos con nombre propio', 'poderes que revelan carácter', 'jerarquías'],
    cliches: ['la liberación se anuncia', 'el orgullo decide el duelo'],
    parody: ['todos los poderes tienen nombres impronunciables', 'el capítulo acaba justo al liberar'],
    palette: ['#08080c', '#1a1a2e', '#4a7fb5', '#c1272d', '#e9edf5'],
    bg: 'azotea nocturna, cielo partido, papel y ceniza suspendidos',
    names: 'japonés, dos kanji',
  },
};

const GENERIC = {
  name: 'mundo propio',
  power: 'sin sistema declarado; se fija en escena',
  scale: 'local',
  tone: 'el que marque el jugador',
  signatures: ['reglas del lugar'],
  cliches: [],
  parody: [],
  palette: ['#0b0d10', '#1c232c', '#3f6d8c', '#d9a441', '#eef2f5'],
  bg: 'interior con una sola fuente de luz y polvo en el aire',
  names: 'coherentes con el lugar',
};

/** Detecta obra por alias en system + primer mensaje. */
export function detectWork(text) {
  for (const [key, profile] of Object.entries(PROFILES)) {
    if (profile.aliases.some((re) => re.test(text))) return key;
  }
  return null;
}

export function isParody(text) {
  return /\bparodia|parody|gag|coña|cachondeo\b/i.test(text);
}

export function isCrossover(text) {
  return /\bcrossover|cruce de obras|cross\b/i.test(text);
}

/** Bloque de distinción: qué hace única a la obra y qué no se puede perder. */
export function buildWorkBlock(key, { parody = false, crossover = false } = {}) {
  const p = PROFILES[key];
  if (!p) return '';

  const lines = [
    `OBRA: ${p.name}`,
    `Sistema de poder: ${p.power}`,
    `Escala: ${p.scale} · Tono: ${p.tone}`,
    `Señales obligatorias: ${p.signatures.join('; ')}`,
    `Términos y nombres: ${p.names}`,
  ];

  if (parody) {
    lines.push(`MODO PARODIA (exagerar, nunca romper la lógica): ${p.parody.join('; ')}. Un gag por turno.`);
  }
  if (crossover) {
    lines.push('MODO CRUCE: declara qué regla de cada obra prevalece. Los sistemas de poder no se suman sin coste.');
  }
  return lines.join('\n');
}

export function palette(key) {
  return (PROFILES[key] || GENERIC).palette;
}

export function backgroundFor(key, rng, mood = '') {
  const p = PROFILES[key] || GENERIC;
  const extra = mood ? `, ${mood}` : '';
  return `${p.bg}${extra}, ${pick(rng, ['niebla baja', 'partículas suspendidas', 'luz lateral dura', 'lluvia fina'])}`;
}

export const works = Object.fromEntries(
  Object.entries(PROFILES).map(([k, v]) => [k, { name: v.name, palette: v.palette }]),
);
