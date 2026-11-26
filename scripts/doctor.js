import fs from 'node:fs';
import config from '../src/config.js';
import log from '../src/logger.js';

async function main() {
  const checks = [];
  const push = (name, ok, detail = '') => checks.push({ name, ok, detail });

  push('node', Number(process.versions.node.split('.')[0]) >= 20, process.versions.node);

  try {
    fs.accessSync(config.dataDir, fs.constants.W_OK);
    push('data dir', true, config.dataDir);
  } catch (error) {
    push('data dir', false, error.message);
  }

  if (config.mail.chain.includes('mailfornet')) {
    if (config.mail.mailfornetKey) {
      try {
        const res = await fetch('https://api.mailfornet.com/v1/usage', {
          headers: { Authorization: `Bearer ${config.mail.mailfornetKey}` },
          signal: AbortSignal.timeout(10_000),
        });
        const body = await res.json().catch(() => ({}));
        push('mailfornet', res.ok, `restantes: ${body?.remaining ?? '?'}`);
      } catch (error) {
        push('mailfornet', false, error.message);
      }
    } else {
      push('mailfornet', true, 'sin clave en la cadena: se usará si se configura');
    }
  }

  try {
    const res = await fetch(`${config.upstream.baseUrl}/models`, { signal: AbortSignal.timeout(10_000) });
    push('upstream', res.status < 500, `HTTP ${res.status}`);
  } catch (error) {
    push('upstream', false, error.message);
  }

  for (const check of checks) {
    (check.ok ? log.ok : log.error)('doctor', `${check.name}: ${check.ok ? 'OK' : 'FALLO'}`, check.detail);
  }
  process.exit(checks.every((c) => c.ok) ? 0 : 1);
}

main();
