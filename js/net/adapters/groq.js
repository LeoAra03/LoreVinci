import { pick, spend, kill } from '../keyring.js';
import { readSse } from './openai.js';

export const label = 'groq';
const URL = 'https://api.groq.com/openai/v1/chat/completions';

export async function chat(msgs, { model = 'llama-3.3-70b-versatile', onToken } = {}) {
  const k = await pick('groq');
  if (!k) throw new Error('sin clave groq');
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
