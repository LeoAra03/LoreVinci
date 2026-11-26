import config from './config.js';
import log from './logger.js';
import { sleep, backoff } from './util.js';
import keyPool from './keyPool.js';
import { registerAccount } from './signupDriver.js';
import { validateKey } from './health.js';
import { providerChain } from './mailProviders.js';

class Provisioner {
  #running = false;
  #state = { attempts: 0, lastError: null, lastSuccessAt: null, blockedUntil: 0 };

  get running() { return this.#running; }
  get state() {
    return {
      ...this.#state,
      running: this.#running,
      blocked: this.#state.blockedUntil > Date.now(),
      providers: providerChain().map((p) => p.name),
    };
  }

  ensureStandby(reason = 'watchdog') {
    if (this.#running) return Promise.resolve(null);
    if (keyPool.readyCount >= config.pool.standbyTarget) return Promise.resolve(null);
    return this.#run(reason);
  }

  provisionNow(reason = 'demanda') {
    return this.#run(reason);
  }

  async #run(reason) {
    if (this.#running) {
      while (this.#running) await sleep(400);
      if (keyPool.readyCount > 0 || keyPool.hasActive()) return null;
    }
    this.#running = true;

    try {
      for (let attempt = 0; attempt < config.signup.maxAttempts; attempt++) {
        this.#state.attempts += 1;
        log.info('provision', `intento ${attempt + 1}/${config.signup.maxAttempts} (${reason})`);

        try {
          const { credential, funded } = await registerAccount();

          if (!funded) {
            const probe = await validateKey(credential);
            if (probe.status !== 402) {
              this.#state.lastError = `sin crédito (${probe.status})`;
              await keyPool.addUnfunded(credential);
              continue;
            }
            await keyPool.addUnfunded(credential);
            this.#state.lastError = 'todos los dominios rechazaron el trial';
            continue;
          }

          const probe = await validateKey(credential);
          if (!probe.ok) {
            this.#state.lastError = `validación ${probe.status}`;
            continue;
          }

          await keyPool.add(credential);
          this.#state.lastSuccessAt = new Date().toISOString();
          this.#state.lastError = null;
          this.#state.blockedUntil = 0;
          log.ok('provision', `reserva lista (${credential.email})`);
          return credential;
        } catch (error) {
          this.#state.lastError = error.message;
          log.warn('provision', `fallo: ${error.message}`);
          if (error.code === 'no_providers') {
            this.#state.blockedUntil = Date.now() + 10 * 60_000;
            break;
          }
          await sleep(error.code === 'signup_wave' ? 30_000 : backoff(attempt, 3_000));
        }
      }

      if (!keyPool.hasActive() && !keyPool.readyCount) {
        log.error('provision', `sin credenciales: ${this.#state.lastError}`);
      }
      return null;
    } finally {
      this.#running = false;
    }
  }
}

export const provisioner = new Provisioner();
export default provisioner;
