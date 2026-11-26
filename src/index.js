import { pathToFileURL } from 'node:url';
import config from './config.js';
import log from './logger.js';
import keyPool from './keyPool.js';
import provisioner from './provisioner.js';
import { ensureDirs, pruneLogs } from './store.js';
import { createServer } from './server.js';
import { startWatchdog, stopWatchdog } from './watchdog.js';
import { validateKey } from './health.js';

/**
 * Arranque del proxy de continuidad. Pensado para embeberse en el main.js
 * de Electron:
 *
 *   import { startContinuity } from './lorevinci-continuity/src/index.js';
 *   const { url, port } = await startContinuity();
 *
 * Con `port: 0` (por defecto) el SO elige puerto libre y se devuelve en `port`.
 */
export async function startContinuity({ port = config.port, host = config.host } = {}) {
  await ensureDirs();
  await keyPool.load();

  // Clave manual de arranque (opcional).
  if (config.pool.bootstrapKey && !keyPool.hasActive()) {
    const credential = {
      key: config.pool.bootstrapKey,
      baseUrl: config.upstream.baseUrl,
      model: config.upstream.model,
    };
    const probe = await validateKey(credential);
    if (probe.ok) {
      await keyPool.add(credential);
      log.ok('boot', 'clave de arranque cargada como ACTIVE');
    } else {
      log.warn('boot', 'BOOTSTRAP_KEY no validada, se ignora');
    }
  }

  const app = createServer();
  const server = await new Promise((resolve, reject) => {
    const s = app.listen(port, host);
    s.once('listening', () => resolve(s));
    s.once('error', reject);
  });

  const realPort = server.address().port;
  log.ok('boot', `proxy escuchando en http://${host}:${realPort}/v1`);

  // Aprovisionamiento en segundo plano: el chat espera (waitForActive) mientras
  // llega la primera credencial; nunca bloquea el arranque.
  provisioner.ensureStandby('arranque');

  startWatchdog();
  const prune = setInterval(
    () => pruneLogs(config.retention.logDays).catch(() => {}),
    config.retention.pruneEveryMs,
  );
  prune.unref();

  return {
    server,
    app,
    port: realPort,
    url: `http://${host}:${realPort}/v1`,
    async close() {
      clearInterval(prune);
      stopWatchdog();
      await new Promise((r) => server.close(r));
    },
  };
}

const isMain = process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href;

if (isMain) {
  const handle = await startContinuity();
  log.info('boot', `conecta tu cliente en ${handle.url} (modelo: ${config.upstream.model})`);

  const shutdown = (signal) => {
    log.warn('boot', `${signal}: cerrando`);
    handle.close().finally(() => process.exit(0));
    setTimeout(() => process.exit(0), 5000).unref();
  };
  process.on('SIGINT', () => shutdown('SIGINT'));
  process.on('SIGTERM', () => shutdown('SIGTERM'));
}
