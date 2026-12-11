export const label = 'puter';

let loaded = null;

async function sdk() {
  if (loaded) return loaded;
  if (typeof document === 'undefined') throw new Error('puter solo en navegador');
  loaded = new Promise((res, rej) => {
    const s = document.createElement('script');
    s.src = 'https://js.puter.com/v2/';
    s.onload = () => res(window.puter);
    s.onerror = rej;
    document.head.append(s);
  });
  return loaded;
}

export async function chat(msgs, { model = 'gpt-4o-mini', onToken } = {}) {
  const puter = await sdk();
  const prompt = msgs.map((m) => `${m.role.toUpperCase()}: ${m.content}`).join('\n\n');
  const r = await puter.ai.chat(prompt, { model, stream: !!onToken });
  if (!onToken) return typeof r === 'string' ? r : r.message.content;
  let out = '';
  for await (const part of r) {
    const tk = part?.text || '';
    if (tk) { out += tk; onToken(tk); }
  }
  return out;
}
