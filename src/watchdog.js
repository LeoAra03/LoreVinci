import config from './config.js';
import log from './logger.js';
import keyPool from './keyPool.js';
import provisioner from './provisioner.js';
import { validateKey } from './health.js';

let timer = null;
let lastValidation = 0;

async function tick() {
  try {
    const active = keyPool.active;
    if (!active) {
      log.warn('watchdog', 'sin cuenta activa: aprovisionando');
      provisioner.ensureStandby('watchdog');
    } else if (Date.now() - lastValidation > config.watchdog.validateActiveMs) {
      lastValidation = Date.now();
      const probe = await validateKey(active);
      if (!probe.ok) {
        await keyPool.invalidate(active.id, 'watchdog_probe_failed');
        await keyPool.swap('watchdog');
      }
    }
    if (keyPool.readyCount < config.pool.standbyTarget) {
      provisioner.ensureStandby('watchdog');
    }
  } catch (error) {
    log.debug('watchdog', error.message);
  }
}

/** Vigilancia periódica: standby completo y activo sano. */
export function startWatchdog() {
  if (timer) return timer;
  timer = setInterval(tick, config.watchdog.intervalMs);
  timer.unref?.();
  log.debug('watchdog', `cada ${config.watchdog.intervalMs / 1000}s`);
  return timer;
}

export function stopWatchdog() {
  if (timer) clearInterval(timer);
  timer = null;
}
