const STOP = new Set(['de', 'la', 'el', 'los', 'las', 'un', 'una', 'que', 'y', 'en', 'con', 'por', 'para', 'del', 'al', 'se', 'su', 'es']);

function trigrams(text) {
  const words = text.toLowerCase().replace(/[^\p{L}\s]/gu, '').split(/\s+/).filter(Boolean);
  const out = [];
  for (let i = 0; i < words.length - 2; i++) {
    if (STOP.has(words[i]) && STOP.has(words[i + 1])) continue;
    out.push(`${words[i]} ${words[i + 1]} ${words[i + 2]}`);
  }
  return out;
}

/** Frases que el modelo ya usó tres veces en los últimos turnos. */
export function detectRepeats(window, limit = 6) {
  const counts = new Map();
  for (const msg of window.slice(-12)) {
    if (msg.role !== 'assistant') continue;
    const text = typeof msg.content === 'string' ? msg.content : '';
    for (const gram of new Set(trigrams(text))) {
      counts.set(gram, (counts.get(gram) || 0) + 1);
    }
  }
  return [...counts.entries()]
    .filter(([, n]) => n >= 3)
    .sort((a, b) => b[1] - a[1])
    .slice(0, limit)
    .map(([gram]) => gram);
}
