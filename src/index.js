import config from './config.js';
import log from './logger.js';
import keyPool from './keyPool.js';
import provisioner from './provisioner.js';
import { ensureDirs, pruneLogs } from './store.js';
import { createServer } from './server.js';
import { freePort, ephemeralToken } from './autoconfig.js';
import { startWatchdog } from './watchdog.js';
import { warm } from './backends.js';

export async function startContinuity() {
  config.port = await freePort();
  config.token = ephemeralToken();
  await ensureDirs();
  await keyPool.load();

  // Nunca se espera al crédito: se calienta la vía y se arranca ya.
  const usable = await Promise.race([
    warm(),
    new Promise((r) => setTimeout(() => r([]), 9000)),
  ]);

  const server = createServer().listen(config.port, '127.0.0.1');
  await new Promise((resolve) => server.once('listening', resolve));

  const stopWatchdog = startWatchdog();
  const prune = setInterval(() => pruneLogs(config.retention.logDays).catch(() => {}), config.retention.pruneEveryMs);
  prune.unref();

  log.info('boot', `listo en 127.0.0.1:${config.port} · vías: ${usable.join(', ') || 'sondeando'}`);
  provisioner.ensureStandby('arranque');

  return {
    baseUrl: `http://127.0.0.1:${config.port}/v1`,
    token: config.token,
    model: config.upstream.model,
    usable,
    async stop() {
      stopWatchdog();
      await new Promise((resolve) => server.close(resolve));
    },
  };
}

export default startContinuity;
