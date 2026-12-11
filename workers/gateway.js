export default {
  async fetch(req, env) {
    const cors = {
      'access-control-allow-origin': '*',
      'access-control-allow-headers': 'content-type,authorization',
      'access-control-allow-methods': 'POST,OPTIONS'
    };
    if (req.method === 'OPTIONS') return new Response(null, { headers: cors });

    const url = new URL(req.url);
    const target = url.searchParams.get('u');
    if (!target) return new Response('falta u', { status: 400, headers: cors });

    const allowed = ['api.openai.com', 'openrouter.ai', 'api.groq.com'];
    if (!allowed.includes(new URL(target).host)) {
      return new Response('host no permitido', { status: 400, headers: cors });
    }

    const r = await fetch(target, {
      method: req.method,
      headers: req.headers,
      body: req.method === 'GET' ? undefined : req.body
    });

    const h = new Headers(r.headers);
    for (const [k, v] of Object.entries(cors)) h.set(k, v);
    return new Response(r.body, { status: r.status, headers: h });
  }
};
