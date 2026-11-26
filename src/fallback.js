import config from './config.js';

const now = () => Math.floor(Date.now() / 1000);

const newId = () => `chatcmpl-fallback-${Date.now().toString(36)}`;

/**
 * Respuesta de emergencia compatible con OpenAI. El cliente nunca ve un crash:
 * recibe un turno de relleno y la partida continúa.
 */
export function sendFallback(res, { stream = false, model, reason = 'error' } = {}) {
  const content = config.fallback.text;

  if (res.headersSent) {
    res.end();
    return;
  }

  if (stream) {
    res.writeHead(200, {
      'Content-Type': 'text/event-stream; charset=utf-8',
      'Cache-Control': 'no-cache, no-transform',
      Connection: 'keep-alive',
      'X-Accel-Buffering': 'no',
      'X-Lorevinci-Fallback': reason,
    });
    const base = {
      id: newId(),
      object: 'chat.completion.chunk',
      created: now(),
      model: model || config.upstream.model,
      choices: [{ index: 0, delta: { role: 'assistant', content }, finish_reason: null }],
    };
    res.write(`data: ${JSON.stringify(base)}\n\n`);
    res.write(
      `data: ${JSON.stringify({ ...base, choices: [{ index: 0, delta: {}, finish_reason: 'stop' }] })}\n\n`,
    );
    res.write('data: [DONE]\n\n');
    res.end();
    return;
  }

  res.setHeader('X-Lorevinci-Fallback', reason);
  res.json({
    id: newId(),
    object: 'chat.completion',
    created: now(),
    model: model || config.upstream.model,
    choices: [{ index: 0, message: { role: 'assistant', content }, finish_reason: 'stop' }],
    usage: { prompt_tokens: 0, completion_tokens: 0, total_tokens: 0 },
  });
}
