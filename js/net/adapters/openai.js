import { pick, spend, kill } from '../keyring.js';

export const label = 'openai';
const URL = 'https://api.openai.com/v1/chat/completions';

export async function chat(msgs, { model = 'gpt-4o-mini', onToken } = {}) {
  const k = await pick('openai');
  if (!k) throw new Error('sin clave openai');
  const r = await fetch(URL, {
    method: 'POST',
    headers: { 'content-type': 'application/json', authorization: `Bearer ${k.key}` },
    body: JSON.stringify({ model, messages: msgs, stream: !!onToken, temperature: 0.9, max_tokens: 700 })
  });
  if (r.status === 401) { await kill(k.id); throw new Error('401'); }
  if (!r.ok) throw new Error(String(r.status));
  await spend(k.id);
  if (!onToken) return (await r.json()).choices[0].message.content;
  return readSse(r, onToken);
}

export async function readSse(r, onToken) {
  const rd = r.body.getReader();
  const dec = new TextDecoder();
  let buf = '', out = '';
  for (;;) {
    const { done, value } = await rd.read();
    if (done) break;
    buf += dec.decode(value, { stream: true });
    const parts = buf.split('\n\n');
    buf = parts.pop() || '';
    for (const p of parts) {
      const line = p.split('\n').find((l) => l.startsWith('data: '));
      if (!line) continue;
      const data = line.slice(6).trim();
      if (data === '[DONE]') continue;
      try {
        const tk = JSON.parse(data).choices?.[0]?.delta?.content || '';
        if (tk) { out += tk; onToken(tk); }
      } catch {}
    }
  }
  return out;
}
