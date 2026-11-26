import fs from 'node:fs/promises';
import config from './config.js';
import log from './logger.js';
import { Mutex, uuid, maskKey } from './util.js';
import { loadPool, savePool } from './store.js';

/**
 * AccountPool con estados ACTIVE / READY / EXHAUSTED / INVALID.
 * Toda mutación pasa por el mutex: el swap es atómico.
 */
class KeyPool {
  #accounts = [];
  #activeId = null;
  #mutex = new Mutex();
  #waiters = [];

  async load() {
    const stored = await loadPool();
    this.#accounts = stored.accounts || [];
    this.#activeId = stored.activeId || null;
    // Recuperación: si el activo guardado ya no sirve, promociona un READY.
    const active = this.#accounts.find((a) => a.id === this.#activeId);
    if (!active || active.state !== 'ACTIVE') {
      this.#activeId = null;
      await this.promoteReady();
    }
    log.info('pool', `cargado: ${this.#accounts.length} cuentas, activo=${maskKey(this.active?.key)}`);
  }

  async #persist() {
    // Archivado: recorta EXHAUSTED antiguos.
    const exhausted = this.#accounts.filter((a) => a.state === 'EXHAUSTED');
    if (exhausted.length > config.pool.maxExhausted) {
      const drop = new Set(
        exhausted
          .sort((a, b) => a.retiredAt.localeCompare(b.retiredAt))
          .slice(0, exhausted.length - config.pool.maxExhausted)
          .map((a) => a.id),
      );
      this.#accounts = this.#accounts.filter((a) => !drop.has(a.id));
    }
    await savePool({ accounts: this.#accounts, activeId: this.#activeId });
  }

  get active() {
    return this.#accounts.find((a) => a.id === this.#activeId && a.state === 'ACTIVE') || null;
  }

  get readyCount() {
    return this.#accounts.filter((a) => a.state === 'READY').length;
  }

  hasActive() {
    return Boolean(this.active);
  }

  snapshot() {
    return {
      active: this.active ? { id: this.active.id, key: maskKey(this.active.key), email: this.active.email } : null,
      ready: this.readyCount,
      unfunded: this.#accounts.filter((a) => a.state === 'UNFUNDED').length,
      exhausted: this.#accounts.filter((a) => a.state === 'EXHAUSTED').length,
      invalid: this.#accounts.filter((a) => a.state === 'INVALID').length,
      accounts: this.#accounts.map((a) => ({
        id: a.id,
        key: maskKey(a.key),
        state: a.state,
        email: a.email,
        uses: a.uses,
        createdAt: a.createdAt,
      })),
    };
  }

  async add(credential) {
    return this.#mutex.run(async () => {
      const account = {
        id: uuid(),
        key: credential.key,
        baseUrl: credential.baseUrl || config.upstream.baseUrl,
        model: credential.model || config.upstream.model,
        email: credential.email || null,
        password: credential.password || null,
        state: 'READY',
        uses: 0,
        createdAt: new Date().toISOString(),
      };
      this.#accounts.push(account);
      await this.#persist();
      log.account(`nueva credencial READY ${maskKey(account.key)} (${account.email || 'sin correo'})`);
      if (!this.#activeId) await this.#promoteLocked();
      this.#flushWaiters();
      return account;
    });
  }

  async addUnfunded(credential) {
    return this.#mutex.run(async () => {
      const exists = this.#accounts.some((a) => a.key === credential.key);
      if (exists) return null;
      const account = {
        id: uuid(),
        key: credential.key,
        baseUrl: credential.baseUrl || config.upstream.baseUrl,
        model: credential.model || config.upstream.model,
        email: credential.email || null,
        password: credential.password || null,
        state: 'UNFUNDED',
        uses: 0,
        createdAt: new Date().toISOString(),
      };
      this.#accounts.push(account);
      await this.#persist();
      log.account(`cuenta sin crédito guardada ${maskKey(account.key)} (${account.email})`);
      return account;
    });
  }

  get unfunded() {
    return this.#accounts.filter((a) => a.state === 'UNFUNDED');
  }

  async fund(accountId) {
    return this.#mutex.run(async () => {
      const account = this.#accounts.find((a) => a.id === accountId);
      if (!account) return null;
      account.state = 'READY';
      await this.#persist();
      log.ok('pool', `cuenta financiada ${maskKey(account.key)} → READY`);
      if (!this.#activeId) await this.#promoteLocked();
      this.#flushWaiters();
      return account;
    });
  }

  async promoteReady() {
    return this.#mutex.run(() => this.#promoteLocked());
  }

  /** Promoción sin reentrar en el mutex (para uso interno dentro de run()). */
  async #promoteLocked() {
    if (this.#activeId) return this.active;
    const next = this.#accounts.find((a) => a.state === 'READY');
    if (!next) return null;
    next.state = 'ACTIVE';
    this.#activeId = next.id;
    await this.#persist();
    log.swap(`promocionada a ACTIVE ${maskKey(next.key)}`);
    return next;
  }

  /** Hot-swap: retira el activo y promociona un READY. Devuelve la nueva cuenta o null. */
  async swap(reason) {
    return this.#mutex.run(async () => {
      const current = this.active;
      if (current) {
        current.state = 'EXHAUSTED';
        current.retiredAt = new Date().toISOString();
        current.retiredReason = reason;
        log.swap(`ACTIVE ${maskKey(current.key)} → EXHAUSTED (${reason})`);
      }
      this.#activeId = null;
      const next = this.#accounts.find((a) => a.state === 'READY');
      if (next) {
        next.state = 'ACTIVE';
        this.#activeId = next.id;
        await this.#persist();
        log.swap(`ACTIVE ${maskKey(next.key)} listo en caliente`);
        return next;
      }
      await this.#persist();
      log.warn('pool', 'swap sin standby disponible');
      return null;
    });
  }

  async invalidate(accountId, reason) {
    return this.#mutex.run(async () => {
      const account = this.#accounts.find((a) => a.id === accountId);
      if (!account) return;
      account.state = 'INVALID';
      account.retiredReason = reason;
      account.retiredAt = new Date().toISOString();
      if (this.#activeId === accountId) this.#activeId = null;
      await this.#persist();
      log.warn('pool', `cuenta ${maskKey(account.key)} marcada INVALID (${reason})`);
    });
  }

  async countUse(accountId) {
    const account = this.#accounts.find((a) => a.id === accountId);
    if (account) account.uses += 1;
  }

  /** Espera a que exista una cuenta activa (máx. timeoutMs). */
  waitForActive(timeoutMs) {
    if (this.hasActive()) return Promise.resolve(this.active);
    return new Promise((resolve) => {
      const timer = setTimeout(() => {
        this.#waiters = this.#waiters.filter((w) => w.resolve !== onReady);
        resolve(null);
      }, timeoutMs);
      const onReady = (account) => {
        clearTimeout(timer);
        resolve(account);
      };
      this.#waiters.push({ resolve: onReady });
    });
  }

  #flushWaiters() {
    const account = this.active;
    if (!account) return;
    const pending = this.#waiters;
    this.#waiters = [];
    for (const waiter of pending) waiter.resolve(account);
  }

  async archiveTo(filePath) {
    await fs.mkdir(path.dirname(filePath), { recursive: true }).catch(() => {});
    await fs.writeFile(filePath, JSON.stringify(this.#accounts, null, 2), { mode: 0o600 });
  }
}

export const keyPool = new KeyPool();
export default keyPool;
