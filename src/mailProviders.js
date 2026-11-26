import fs from 'node:fs/promises';
import path from 'node:path';
import config from './config.js';
import log from './logger.js';

const TIMEOUT = 60_000;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const DENIED_FILE = path.join(config.dataDir, 'denied-domains.json');
const COOLDOWN = 10 * 60_000;

const cooldown = new Map();
const deniedDomains = new Set();
let deniedLoaded = false;

async function loadDenied() {
  if (deniedLoaded) return;
  deniedLoaded = true;
  try {
    const raw = JSON.parse(await fs.readFile(DENIED_FILE, 'utf8'));
    for (const [domain, at] of Object.entries(raw)) {
      if (Date.now() - at < 7 * 86_400_000) deniedDomains.add(domain);
    }
  } catch { /* sin archivo */ }
}

async function saveDenied() {
  const out = Object.fromEntries([...deniedDomains].map((d) => [d, Date.now()]));
  await fs.writeFile(DENIED_FILE, JSON.stringify(out), { mode: 0o600 }).catch(() => {});
}

export async function markDenied(domain) {
  await loadDenied();
  if (domain) {
    deniedDomains.add(domain);
    await saveDenied();
    log.warn('mail', `dominio marcado como rechazado: ${domain}`);
  }
}

async function jsonFetch(url, options = {}) {
  const res = await fetch(url, { ...options, signal: AbortSignal.timeout(TIMEOUT) });
  const text = await res.text();
  let body = null;
  try { body = text ? JSON.parse(text) : null; } catch { /* no json */ }
  if (!res.ok) {
    const err = new Error(`HTTP ${res.status}: ${text.slice(0, 140)}`);
    err.status = res.status;
    throw err;
  }
  return body;
}

function cooled(name) {
  const until = cooldown.get(name) || 0;
  return until > Date.now();
}

function cool(name, ms = COOLDOWN) {
  cooldown.set(name, Date.now() + ms);
  log.warn('mail', `${name} en enfriamiento ${Math.round(ms / 1000)}s`);
}

/* ─── genérico tipo mail.tm (mail.tm y mail.gw) ─── */
function mailboxClone(name, base) {
  return {
    name,
    base,
    token: null,

    async createInbox() {
      await loadDenied();
      const domains = await jsonFetch(`${base}/domains`);
      const list = (domains?.['hydra:member'] || []).map((d) => d.domain).filter(Boolean);
      if (!list.length) throw new Error(`${name} sin dominios`);

      const preferred = (config.mail.domainPreference || []).filter((d) => list.includes(d));
      const fresh = list.filter((d) => !deniedDomains.has(d));
      const pool = [...preferred, ...fresh.filter((d) => !preferred.includes(d))];
      const domain = pool[0] || list[0];

      const address = `lv${Date.now().toString(36)}${Math.random().toString(36).slice(2, 6)}@${domain}`;
      const password = crypto.randomUUID();

      await jsonFetch(`${base}/accounts`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ address, password }),
      });
      const auth = await jsonFetch(`${base}/token`, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ address, password }),
      });
      this.token = auth.token;
      return { address, domain, provider: name };
    },

    async waitForLink(_address, waitSeconds = 60) {
      const deadline = Date.now() + waitSeconds * 1000;
      while (Date.now() < deadline) {
        const list = await jsonFetch(`${base}/messages`, {
          headers: { Authorization: `Bearer ${this.token}` },
        });
        for (const msg of list?.['hydra:member'] || []) {
          const detail = await jsonFetch(`${base}/messages/${msg.id}`, {
            headers: { Authorization: `Bearer ${this.token}` },
          });
          const hit = /https?:\/\/[^\s"'<>]*trial=[a-f0-9]{32}[^\s"'<>]*/i.exec(
            [detail?.html, detail?.text].filter(Boolean).join('\n'),
          );
          if (hit) return hit[0];
        }
        await sleep(4000);
      }
      return null;
    },

    async deleteInbox() {},
  };
}

const mailTm = mailboxClone('mail.tm', config.mail.mailTmBaseUrl);
const mailGw = mailboxClone('mail.gw', config.mail.mailGwBaseUrl);

/* ─── 1secmail (dos hosts) ─── */
const oneSecMail = {
  name: '1secmail',
  hosts: ['https://www.1secmail.com/api/v1/', 'https://api.1secmail.com/api/v1/'],
  host: 0,

  async createInbox() {
    await loadDenied();
    const base = this.hosts[this.host % this.hosts.length];
    const domains = await jsonFetch(`${base}?action=getDomainList`);
    const list = Array.isArray(domains) ? domains : [];
    if (!list.length) throw new Error('1secmail sin dominios');
    const fresh = list.filter((d) => !deniedDomains.has(d));
    const domain = fresh[0] || list[0];
    const address = `lv${Date.now().toString(36)}@${domain}`;
    return { address, domain, provider: this.name };
  },

  async waitForLink(address, waitSeconds = 60) {
    const base = this.hosts[this.host % this.hosts.length];
    const [login, domain] = address.split('@');
    const deadline = Date.now() + waitSeconds * 1000;
    while (Date.now() < deadline) {
      const list = await jsonFetch(`${base}?action=getMessages&login=${login}&domain=${domain}`);
      for (const msg of Array.isArray(list) ? list : []) {
        const detail = await jsonFetch(
          `${base}?action=readMessage&login=${login}&domain=${domain}&id=${msg.id}`,
        );
        const hit = /https?:\/\/[^\s"'<>]*trial=[a-f0-9]{32}[^\s"'<>]*/i.exec(
          [detail?.htmlBody, detail?.textBody, detail?.body].filter(Boolean).join('\n'),
        );
        if (hit) return hit[0];
      }
      await sleep(4000);
    }
    return null;
  },

  async deleteInbox() {},
};

/* ─── mailfornet (requiere clave) ─── */
const mailfornet = {
  name: 'mailfornet',
  headers(extra = {}) {
    return {
      Authorization: `Bearer ${config.mail.mailfornetKey}`,
      'Content-Type': 'application/json',
      ...extra,
    };
  },

  async createInbox() {
    const body = await jsonFetch('https://api.mailfornet.com/v1/inboxes', {
      method: 'POST',
      headers: this.headers({ 'Idempotency-Key': crypto.randomUUID() }),
      body: JSON.stringify({ ttlMinutes: 30 }),
    });
    if (!body?.address) throw new Error('mailfornet sin dirección');
    return { address: body.address, domain: body.address.split('@')[1], provider: this.name };
  },

  async waitForLink(address, waitSeconds = 60) {
    const list = await jsonFetch(
      `https://api.mailfornet.com/v1/inboxes/${encodeURIComponent(address)}/messages?wait=${waitSeconds}`,
      { headers: this.headers() },
    );
    for (const msg of list?.messages || []) {
      const detail = await jsonFetch(
        `https://api.mailfornet.com/v1/messages/${msg.id}?address=${encodeURIComponent(address)}`,
        { headers: this.headers() },
      );
      if (detail?.verificationLink) return detail.verificationLink;
    }
    return null;
  },

  async deleteInbox(address) {
    await fetch(`https://api.mailfornet.com/v1/inboxes/${encodeURIComponent(address)}`, {
      method: 'DELETE',
      headers: this.headers(),
    }).catch(() => {});
  },
};

const registry = { 'mail.tm': mailTm, 'mail.gw': mailGw, '1secmail': oneSecMail, mailfornet };

/** Lista ordenada de proveedores usables ahora mismo. */
export function providerChain() {
  const out = [];
  for (const name of config.mail.chain) {
    const provider = registry[name];
    if (!provider) continue;
    if (name === 'mailfornet' && !config.mail.mailfornetKey) continue;
    if (cooled(name)) continue;
    out.push(provider);
  }
  return out;
}

export function penalize(name, error) {
  if (error?.status === 429) cool(name, 10 * 60_000);
  else if (error?.status === 401) cool(name, 60 * 60_000);
  else cool(name, 60_000);
}

export function mailStatus() {
  return {
    chain: config.mail.chain,
    usable: providerChain().map((p) => p.name),
    cooled: [...cooldown.entries()].filter(([, until]) => until > Date.now()).map(([n]) => n),
    mailfornetKey: Boolean(config.mail.mailfornetKey),
    deniedDomains: [...deniedDomains],
  };
}
