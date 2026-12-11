export const ACTS = [
  'acto I — el encargo',
  'acto II — el precio',
  'acto III — la grieta',
  'acto IV — la noche larga',
  'acto V — lo que queda'
];

export function actFor(turn) {
  return Math.min(4, Math.floor(turn / 24));
}

export function isActClose(turn) {
  return turn > 0 && turn % 24 === 0;
}

export function label(turn) {
  return ACTS[actFor(turn)];
}
