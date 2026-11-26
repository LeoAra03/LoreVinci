import crypto from 'node:crypto';

function textOf(content) {
  if (typeof content === 'string') return content;
  if (Array.isArray(content)) return content.map((p) => textOf(p?.text ?? p)).join(' ');
  if (content && typeof content === 'object') return JSON.stringify(content);
  return String(content ?? '');
}

/**
 * Identidad de partida: la declara el cliente (X-Session-Id) o se deriva
 * de la huella de la conversación (system + primer mensaje de usuario).
 */
export function deriveSessionId(messages, headerId) {
  if (headerId) return String(headerId).replace(/[^\w.-]/g, '_').slice(0, 64);
  const system = messages.find((m) => m.role === 'system');
  const firstUser = messages.find((m) => m.role === 'user');
  const fingerprint = `${textOf(system?.content)}|${textOf(firstUser?.content)}`;
  return `fp_${crypto.createHash('sha256').update(fingerprint).digest('hex').slice(0, 20)}`;
}
