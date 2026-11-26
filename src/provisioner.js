import config from './config.js';
import log from './logger.js';
import { sleep, backoff } from './util.js';
import keyPool from './keyPool.js';
import { registerAccount } from './signupDriver.js';
import { validateKey } from './health.js';

/**
 * Worker asíncrono. Nunca se espera desde el chat salvo emergencia (402).
 */
class Provisioner {
  #running = false;
  #queue = [];
  #state = { attempts: 0, lastError: null, lastSuccessAt: null, lastAttemptAt: null };

  get running() {
    return this.#running;
  }

  get state() {
    return { ...this.#state, queued: this.#queue.length, running: this.#running };
  }

  /** Encola un aprovisionamiento (idempotente por tamaño de cola). */
  ensureStandby(reason = 'preventivo') {
    if (this.#running) return Promise.resolve(null);
    if (keyPool.readyCount >= config.pool.standbyTarget) return Promise.resolve(null);
    if (this.#queue.length >= 2) return this.#queue[0];
    const job = this.#run(reason);
    this.#queue.push(job);
    return job;
  }

  /** Aprovisionamiento con espera (usado por el arranque y por 402 sin standby). */
  async provisionNow(reason = 'demanda') {
    const job = this.#run(reason);
    this.#queue.push(job);
    return job;
  }

  async #run(reason) {
    if (this.#running) {
      // Espera al que ya está en curso y reintenta si no dejó standby.
      while (this.#running) await sleep(500);
      if (keyPool.readyCount >= 1 || keyPool.hasActive()) return null;
    }
    this.#running = true;
    this.#state.lastAttemptAt = new Date().toISOString();

    try {
      for (let attempt = 0; attempt < config.signup.maxAttempts; attempt++) {
        this.#state.attempts += 1;
        log.info('provision', `intento ${attempt + 1}/${config.signup.maxAttempts} (${reason})`);

        try {
          const credential = await registerAccount();

          const probe = await validateKey(credential);
          if (!probe.ok) {
            this.#state.lastError = `validación ${probe.status}`;
            log.warn('provision', 'credencial no validada, descartada');
            continue;
          }

          await keyPool.add(credential);
          this.#state.lastSuccessAt = new Date().toISOString();
          this.#state.lastError = null;
          log.ok('provision', `standby listo (${credential.email})`);
          return credential;
        } catch (error) {
          this.#state.lastError = error.message;
          log.warn('provision', `fallo: ${error.message}`);
          if (error.code === 'signup_wave') {
            await sleep(30_000);
          } else {
            await sleep(backoff(attempt, 4_000));
          }
        }
      }
      log.error('provision', 'agotados los intentos de aprovisionamiento');
      return null;
    } finally {
      this.#running = false;
      this.#queue = this.#queue.filter((j) => j !== null);
    }
  }
}

export const provisioner = new Provisioner();
export default provisioner;
