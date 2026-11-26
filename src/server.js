import express from 'express';
import config from './config.js';
import log from './logger.js';
import keyPool from './keyPool.js';
import provisioner from './provisioner.js';
import { executeWithContinuity, UpstreamError } from './upstream.js';
import { deriveSessionId } from './sessionFingerprint.js';
import { sendFallback } from './fallback.js';
import * as memory from './memoryManager.js';
import * as engine from './engine/index.js';
import { sceneVisual } from './engine/visuals.js';
import { getSession, withSession, pushToWindow, listSessions } from './sessions.js';
import { appendSessionLog } from './store.js';

export function createServer() {
  const app = express();
  app.disable('x-powered-by');
  app.use(express.json({ limit: '8mb' }));

  app.use((req, res, next) => {
    res.setHeader('Access-Control-Allow-Origin', '*');
    res.setHeader('Access-Control-Allow-Headers', '*');
    res.setHeader('Access-Control-Allow-Methods', 'GET,POST,OPTIONS');
    res.setHeader('Access-Control-Expose-Headers', 'X-Scene-Mood, X-Scene-Palette, X-Scene-Work, X-Lorevinci-Death, X-Lorevinci-Fallback');
    if (req.method === 'OPTIONS') return res.sendStatus(204);
    next();
  });

  app.use((req, res, next) => {
    if (req.path === '/health') return next();
    const given = (req.headers.authorization || '').replace(/^Bearer\s+/i, '') || req.headers['x-api-key'];
    if (config.token && given !== config.token) {
      return res.status(401).json({ error: { message: 'no autorizado' } });
    }
    next();
  });

  app.get('/health', (_req, res) => {
    const pool = keyPool.snapshot();
    res.json({
      ok: true,
      ready: keyPool.hasActive(),
      credit: pool.unfunded > 0 || keyPool.hasActive(),
      unfunded: pool.unfunded,
      provisioner: provisioner.state.lastError,
    });
  });

  app.get('/admin/state', async (_req, res) => {
    res.json({
      pool: keyPool.snapshot(),
      provisioner: provisioner.state,
      sessions: await listSessions(),
      thresholds: config.continuity,
    });
  });

  app.post('/admin/provision', async (_req, res) => {
    provisioner.ensureStandby('manual');
    res.status(202).json({ ok: true, queued: true });
  });

  app.post('/admin/reclaim', async (_req, res) => {
    const { reclaimTrial } = await import('./signupDriver.js');
    let funded = 0;
    for (const account of keyPool.unfunded.slice(0, 10)) {
      try {
        const result = await reclaimTrial(account);
        if (result.funded) {
          await keyPool.fund(account.id);
          funded += 1;
        }
        await new Promise((r) => setTimeout(r, 2500));
      } catch { /* sigue con la siguiente */ }
    }
    res.json({ ok: true, funded, pending: keyPool.unfunded.length });
  });

  app.get('/admin/sessions/:id', async (req, res) => {
    const session = await getSession(req.params.id);
    res.json({
      id: session.id,
      interactionCount: session.interactionCount,
      totalInteractions: session.totalInteractions,
      windowMessages: session.window.length,
      summary: session.continuitySummary,
      generation: session.generation,
      lastError: session.lastError,
      engine: session.engine,
    });
  });

  app.post('/admin/sessions/:id/reset', async (req, res) => {
    try {
      const result = await withSession(req.params.id, async (session) => {
        const summary = await memory.compress(session, 'manual');
        await keyPool.swap('manual');
        memory.rebuildWindow(session, summary);
        return { summary, generation: session.generation };
      });
      res.json({ ok: true, ...result });
    } catch (error) {
      res.status(500).json({ ok: false, error: error.message });
    }
  });

  app.get('/v1/models', (_req, res) => {
    res.json({ object: 'list', data: [{ id: config.upstream.model, object: 'model', owned_by: 'lorevinci' }] });
  });

  app.get('/v1/scene-visual', async (req, res) => {
    const session = await getSession(String(req.query.session || 'default'));
    res.json(sceneVisual(engine.ensureState(session), session.id));
  });

  app.post('/v1/chat/completions', async (req, res) => {
    const body = req.body || {};
    const messages = Array.isArray(body.messages) ? body.messages : null;
    const lastUser = messages && [...messages].reverse().find((m) => m.role === 'user');

    if (!messages?.length || !lastUser) {
      return sendFallback(res, { stream: Boolean(body.stream), model: body.model, reason: 'bad_request' });
    }

    const sessionId = deriveSessionId(messages, req.headers['x-session-id']);
    const userText = typeof lastUser.content === 'string' ? lastUser.content : JSON.stringify(lastUser.content);

    try {
      const prepared = await withSession(sessionId, async (session) => {
        if (!session.systemPrompt) {
          session.systemPrompt = messages.find((m) => m.role === 'system')?.content || '';
        }

        pushToWindow(session, { role: 'user', content: lastUser.content }, config.continuity.maxWindow);
        memory.record(session.id, 'user', userText);
        session.interactionCount += 1;
        session.totalInteractions += 1;

        await appendSessionLog(session.id, {
          type: 'user', content: userText, turn: session.totalInteractions, at: new Date().toISOString(),
        });

        if (
          session.interactionCount >= config.continuity.preProvisionAt &&
          keyPool.readyCount < config.pool.standbyTarget
        ) {
          provisioner.ensureStandby(`turno ${session.interactionCount}`);
        }

        const turn = await engine.beforeTurn(session, userText);

        if (memory.shouldReset(session)) {
          const summary = await memory.compress(session, `turno ${session.interactionCount}`);
          await keyPool.swap(`umbral ${session.interactionCount}`);
          memory.rebuildWindow(session, summary);
          provisioner.ensureStandby('post-reset');
        }

        const systemContent = [
          session.systemPrompt,
          turn.prompt,
          session.continuitySummary ? `\n\n=== CONTINUIDAD PREVIA ===\n${session.continuitySummary}\n=== FIN ===` : '',
        ].filter(Boolean).join('\n\n');

        return {
          payload: [...(systemContent ? [{ role: 'system', content: systemContent }] : []), ...session.window],
          death: turn.death,
        };
      });

      const visual = sceneVisual(engine.ensureState(await getSession(sessionId)), sessionId);
      const upstreamBody = { ...body, messages: prepared.payload };
      delete upstreamBody.session_id;

      const { response } = await executeWithContinuity(upstreamBody);

      const visualHeaders = {
        'X-Lorevinci-Death': prepared.death ? '1' : '0',
        'X-Scene-Mood': visual.mood,
        'X-Scene-Palette': visual.palette.join(','),
        ...(visual.work ? { 'X-Scene-Work': visual.work } : {}),
      };

      if (body.stream) {
        res.writeHead(200, {
          'Content-Type': 'text/event-stream; charset=utf-8',
          'Cache-Control': 'no-cache, no-transform',
          Connection: 'keep-alive',
          'X-Accel-Buffering': 'no',
          ...visualHeaders,
        });

        const decoder = new TextDecoder();
        let sse = '';
        try {
          for await (const chunk of response.body) {
            sse += decoder.decode(chunk, { stream: true });
            if (!res.write(chunk)) await new Promise((r) => res.once('drain', r));
          }
        } catch (error) {
          log.debug('chat', `stream cortado: ${error.message}`);
        } finally {
          res.end();
        }

        await persistAssistant(sessionId, userText, sse);
        return;
      }

      const data = await response.json();
      await persistAssistant(sessionId, userText, '', data);
      for (const [key, value] of Object.entries(visualHeaders)) res.setHeader(key, value);
      res.json(data);
    } catch (error) {
      log.warn('chat', `fallo total: ${error.message}`);
      await withSession(sessionId, (s) => { s.lastError = error.message; }).catch(() => {});
      provisioner.ensureStandby('fallo-chat');
      return sendFallback(res, {
        stream: Boolean(body.stream),
        model: body.model,
        reason: error instanceof UpstreamError ? String(error.status) : 'error',
      });
    }
  });

  async function persistAssistant(sessionId, userText, sse, json) {
    let content = json?.choices?.[0]?.message?.content || '';
    if (!content && sse) {
      for (const line of sse.split('\n')) {
        if (!line.startsWith('data:')) continue;
        const payload = line.slice(5).trim();
        if (!payload || payload === '[DONE]') continue;
        try { content += JSON.parse(payload)?.choices?.[0]?.delta?.content || ''; } catch { /* parcial */ }
      }
    }
    if (!content) return;

    await withSession(sessionId, async (session) => {
      const text = engine.decorate(engine.ensureState(session), content);
      pushToWindow(session, { role: 'assistant', content: text }, config.continuity.maxWindow);
      memory.record(session.id, 'assistant', content);
      await appendSessionLog(session.id, {
        type: 'assistant', content, turn: session.totalInteractions, at: new Date().toISOString(),
      });
      await engine.afterTurn(session, userText, content);
    }).catch((error) => log.warn('chat', `post-turno: ${error.message}`));
  }

  app.use((_error, _req, res, _next) => {
    if (res.headersSent) return;
    sendFallback(res, { stream: false, reason: 'exception' });
  });

  return app;
}

export { getSession, withSession };
