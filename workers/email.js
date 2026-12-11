const LINK = /https?:\/\/[^\s"'<>]+\/(?:verify|confirm|activate)[^\s"'<>]*/i;

export default {
  async email(message, env) {
    const raw = await new Response(message.raw).text();
    const m = raw.match(LINK);
    const to = message.to;
    const row = { to, at: Date.now(), link: m ? m[0] : null, subject: message.headers.get('subject') };
    await env.KV.put(`verify:${to}`, JSON.stringify(row), { expirationTtl: 86400 });
    if (m) await env.KV.put(`link:${to}`, m[0], { expirationTtl: 86400 });
  }
};
