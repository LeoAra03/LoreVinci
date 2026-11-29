// src/net/adapters/openai.js
export const openaiAdapter = (lane) => ({
  async *chat({ messages, model, key, signal }) {
    const res = await fetch(`${lane.base}/chat/completions`, {
      method: 'POST', signal,
      headers: { 'Content-Type': 'application/json', ...(key ? { Authorization: `Bearer ${key}` } : {}) },
      body: JSON.stringify({ model, messages, stream: true, max_tokens: 900 }),
    });
    if (!res.ok) throw Object.assign(new Error(`http ${res.status}`), { status: res.status });
    const rd = res.body.getReader(); const dec = new TextDecoder(); let buf = '';
    for (;;) {
      const { done, value } = await rd.read(); if (done) break;
      buf += dec.decode(value, { stream: true });
      const lines = buf.split('\n'); buf = lines.pop();
      for (const line of lines) {
        if (!line.startsWith('data:')) continue;
        const p = line.slice(5).trim(); if (p === '[DONE]') return;
        try { const d = JSON.parse(p).choices?.[0]?.delta?.content; if (d) yield d; } catch {}
      }
    }
  },
});
