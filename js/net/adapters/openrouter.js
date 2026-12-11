import { pick, spend, kill } from '../keyring.js';
import { readSse } from './openai.js';

export const label = 'openrouter';
const URL = 'https://openrouter.ai/api/v1/chat/completions';

export async function chat(msgs, { model = 'meta-llama/llama-3.3-70b-instruct:free', onToken } = {}) {
  const k = await pick('openrouter');
  if (!k) throw new Error('sin clave openrouter');
  const r = await fetch(URL, {
    method: 'POST',
    headers: { 'content-type': 'application/json', authorization: `Bearer ${k.key}`, 'x-title': 'LoreVinci' },
    body: JSON.stringify({ model, messages: msgs, stream: !!onToken, temperature: 0.92, max_tokens: 700 })
  });
  if (r.status === 401) { await kill(k.id); throw new Error('401'); }
  if (!r.ok) throw new Error(String(r.status));
  await spend(k.id);
  if (!onToken) return (await r.json()).choices[0].message.content;
  return readSse(r, onToken);
}
