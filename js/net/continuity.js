export function snapshot(text) {
  const clean = (text || '').trim();
  if (!clean) return '';
  const paras = clean.split(/\n+/).filter(Boolean);
  return paras.slice(-2).join('\n');
}

export function resumePrompt(partial) {
  return `Ya has narrado hasta aquí. Continúa desde el corte exacto, sin repetir ni resumir:\n---\n${partial}\n---`;
}

export function merge(partial, rest) {
  return `${partial.trim()}\n${rest.trim()}`.trim();
}
