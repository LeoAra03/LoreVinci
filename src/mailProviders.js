import crypto from 'node:crypto';
import config from './config.js';
import { log } from './logger.js';

/**
 * Proveedores de correo desechable. Contrato:
 *   createInbox()            -> { address, provider }
 *   waitForVerificationLink(address, opts) -> { link, code, raw } | null
 *   deleteInbox(address)     -> void
 */

const TIMEOUT = 90_000;

async function jsonFetch(url, options = {}) {
  const res = await fetch(url, { ...options, signal: AbortSignal.timeout(TIMEOUT) });
  const text = await res.text();
  let body;
  try {
    body = text ? JSON.parse(text) : null;
  } catch {
    body = { raw: text };
  }
  if (!res.ok) {
    throw new Error(`HTTP ${res.status} ${url}: ${text.slice(0, 200)}`);
  }
  return body;
}

/* ───────────── mailfornet ───────────── */

const mailfornet = {
  name: 'mailfornet',
  apiBase: 'https://api.mailfornet.com/v1',

  headers(extra = {}) {
    return {
      Authorization: `Bearer ${config.mail.mailfornetKey}`,
      'Content-Type': 'application/json',
      ...extra,
    };
  },

  async createInbox() {
    const body = await jsonFetch(`${this.apiBase}/inboxes`, {
      method: 'POST',
      headers: this.headers({ 'Idempotency-Key': crypto.randomUUID() }),
      body: JSON.stringify({ ttlMinutes: 30 }),
    });
    if (!body?.address) throw new Error('mailfornet no devolvió dirección');
    return { address: body.address, provider: this.name };
  },

  async waitForVerificationLink(address, { since = 0, waitSeconds = 60 } = {}) {
    const params = new URLSearchParams({ wait: String(waitSeconds), since: String(since) });
    const list = await jsonFetch(
      `${this.apiBase}/inboxes/${encodeURIComponent(address)}/messages?${params}`,
      { headers: this.headers() },
    );
    for (const msg of list?.messages || []) {
      const detail = await jsonFetch(
        `${this.apiBase}/messages/${encodeURIComponent(msg.id)}?address=${encodeURIComponent(address)}`,
        { headers: this.headers() },
      );
      const link = detail?.verificationLink || detail?.links?.[0]?.url;
      if (link) return { link, code: detail?.code || null, raw: detail };
    }
    return null;
  },

  async deleteInbox(address) {
    await fetch(`${this.apiBase}/inboxes/${encodeURIComponent(address)}`, {
      method: 'DELETE',
      headers: this.headers(),
    }).catch(() => {});
  },
};

/* ───────────── mail.tm (fallback sin clave) ───────────── */

const mailTmTokens = new Map(); // address -> bearer token

const mailTm = {
  name: 'mail.tm',
  async createInbox() {
    const domains = await jsonFetch(`${config.mail.mailTmBaseUrl}/domains`);
    const domain = domains?.['hydra:member']?.[0]?.domain || domains?.domains?.[0]?.domain;
    if (!domain) throw new Error('mail.tm sin dominios disponibles');
    const local = `lv${Date.now().toString(36)}${Math.random().toString(36).slice(2, 7)}`;
    const password = crypto.randomUUID();
    const address = `${local}@${domain}`;
    await jsonFetch(`${config.mail.mailTmBaseUrl}/accounts`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ address, password }),
    });
    const token = await jsonFetch(`${config.mail.mailTmBaseUrl}/token`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ address, password }),
    });
    mailTmTokens.set(address, token?.token);
    return { address, provider: this.name };
  },

  async waitForVerificationLink(address, { waitSeconds = 60 } = {}) {
    const deadline = Date.now() + waitSeconds * 1000;
    const bearer = mailTmTokens.get(address);
    while (Date.now() < deadline) {
      const list = await jsonFetch(`${config.mail.mailTmBaseUrl}/messages`, {
        headers: { Authorization: `Bearer ${bearer}` },
      });
      for (const msg of list?.['hydra:member'] || []) {
        const detail = await jsonFetch(`${config.mail.mailTmBaseUrl}/messages/${msg.id}`, {
          headers: { Authorization: `Bearer ${bearer}` },
        });
        const html = [detail?.html, detail?.text].filter(Boolean).join('\n');
        const match = /https?:\/\/[^\s"'<>]*trial=[a-f0-9]{32}[^\s"'<>]*/i.exec(html);
        if (match) return { link: match[0], code: null, raw: detail };
      }
      await new Promise((r) => setTimeout(r, 4000));
    }
    return null;
  },

  async deleteInbox(address) {
    mailTmTokens.delete(address);
  },
};

/* ───────────── 1secmail ───────────── */

const oneSecMail = {
  name: '1secmail',
  async createInbox() {
    const list = await jsonFetch(
      `${config.mail.oneSecMailBaseUrl}?action=getDomainList`,
    );
    const domain = Array.isArray(list) ? list[0] : null;
    if (!domain) throw new Error('1secmail sin dominios');
    const local = `lv${Date.now().toString(36)}`;
    return { address: `${local}@${domain}`, provider: this.name };
  },

  async waitForVerificationLink(address, { waitSeconds = 60 } = {}) {
    const [login, domain] = address.split('@');
    const deadline = Date.now() + waitSeconds * 1000;
    while (Date.now() < deadline) {
      const list = await jsonFetch(
        `${config.mail.oneSecMailBaseUrl}?action=getMessages&login=${login}&domain=${domain}`,
      );
      for (const msg of Array.isArray(list) ? list : []) {
        const detail = await jsonFetch(
          `${config.mail.oneSecMailBaseUrl}?action=readMessage&login=${login}&domain=${domain}&id=${msg.id}`,
        );
        const html = [detail?.htmlBody, detail?.textBody, detail?.body].filter(Boolean).join('\n');
        const match = /https?:\/\/[^\s"'<>]*trial=[a-f0-9]{32}[^\s"'<>]*/i.exec(html);
        if (match) return { link: match[0], code: null, raw: detail };
      }
      await new Promise((r) => setTimeout(r, 4000));
    }
    return null;
  },

  async deleteInbox() {},
};

const providers = { mailfornet, 'mail.tm': mailTm, '1secmail': oneSecMail };

export function getMailProvider(name = config.mail.chain[0]) {
  const provider = providers[name];
  if (!provider) throw new Error(`Proveedor de correo desconocido: ${name}`);
  log.debug('mail', `proveedor seleccionado: ${name}`);
  return provider;
}

/** Cadena completa de proveedores, en orden. */
export function getMailChain() {
  return config.mail.chain.map((name) => getMailProvider(name));
}
