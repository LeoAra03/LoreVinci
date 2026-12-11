export const label = 'ollama';
const URL = 'http://localhost:11434/api/chat';

export async function chat(msgs, { model = 'llama3.1', onToken } = {}) {
  const r = await fetch(URL, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ model, messages: msgs, stream: !!onToken })
  });
  if (!r.ok) throw new Error(String(r.status));
  if (!onToken) return (await r.json()).message.content;
  const rd = r.body.getReader();
  const dec = new TextDecoder();
  let out = '';
  for (;;) {
    const { done, value } = await rd.read();
    if (done) break;
    for (const line of dec.decode(value, { stream: true }).split('\n').filter(Boolean)) {
      try { const tk = JSON.parse(line).message?.content || ''; if (tk) { out += tk; onToken(tk); } } catch {}
    }
  }
  return out;
}
