import config from './config.js';
import log from './logger.js';
import keyPool from './keyPool.js';
import provisioner from './provisioner.js';
import { validateKey } from './health.js';
import { warm, current } from './backends.js';

export function startWatchdog() {
  let lastValidation = 0;

  const tick = async () => {
    try {
      if (!keyPool.hasActive()) await provisioner.provisionNow('watchdog');
      else if (keyPool.readyCount < config.pool.standbyTarget) provisioner.ensureStandby('watchdog');

      if (!current()) {
        log.debug('watchdog', 'sin vías vivas: re-sondeo');
        await warm();
      }

      if (keyPool.hasActive() && Date.now() - lastValidation > config.watchdog.validateActiveMs) {
        lastValidation = Date.now();
        const active = keyPool.active;
        const probe = await validateKey(active);
        if (!probe.ok && probe.status !== 429) {
          await keyPool.invalidate(active.id, `watchdog_${probe.status}`);
          await keyPool.swap('watchdog');
        }
      }
    } catch (error) {
      log.warn('watchdog', error.message);
    }
  };

  tick();
  const timer = setInterval(tick, config.watchdog.intervalMs);
  timer.unref();
  return () => clearInterval(timer);
}
