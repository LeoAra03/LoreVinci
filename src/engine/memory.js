// src/engine/memory.js
export function packContext(s, budget) {
  const out = [];
  const push = (layer, text, cap) => {
    if (!text) return;
    const t = text.slice(0, cap); out.push({ role: 'system', content: `[${layer}]\n${t}` });
    budget -= t.length / 3.6;
  };
  push('BIBLIA', s.bible, 900);            // L3: mundo, reglas, voces
  push('ARCO', s.arcDigest.at(-1), 700);   // L2: resumen del arco
  push('ESCENA', s.sceneDigest.at(-1), 500); // L1: resumen de escena
  push('CANON', s.canon.top(12).map((c) => `- ${c.fact}`).join('\n'), 600);
  for (const m of s.window.slice(-10)) out.push(m);   // L0: literal
  return out.slice(-24);
}
