import 'dotenv/config';
import path from 'node:path';
import os from 'node:os';
import fs from 'node:fs';

const num = (n, f) => (Number.isFinite(Number(process.env[n])) ? Number(process.env[n]) : f);
const flag = (n, f) => (process.env[n] === undefined ? f : process.env[n] === '1');

function dataDir() {
  const root = process.env.LOREVINCI_DATA_DIR || path.join(os.homedir(), '.lorevinci', 'continuity');
  fs.mkdirSync(root, { recursive: true });
  return root;
}

/** Configuración consolidada: única fuente de verdad del proxy y del motor. */
export const config = {
  host: process.env.HOST || '127.0.0.1',
  port: num('PORT', 0),
  token: process.env.PROXY_TOKEN || '',
  debug: flag('LOREVINCI_DEBUG', false),
  dataDir: path.resolve(dataDir()),

  upstream: {
    baseUrl: 'https://api.unsecureapikeys.com/v1',
    model: 'uncensored',
    timeoutMs: num('UPSTREAM_TIMEOUT_MS', 180_000),
  },

  continuity: {
    preProvisionAt: num('PRE_PROVISION_AT', 200),
    resetAt: num('RESET_AT', 250),
    keepLiteral: 10,
    maxWindow: 40,
    summaryMaxTokens: 800,
    summaryTemperature: 0.3,
    dumpChunk: 250,
  },

  pool: {
    standbyTarget: num('STANDBY_TARGET', 2),
    maxExhausted: 50,
    retryAttempts: 3,
    retryBaseDelayMs: 800,
    swapOn429: true,
    bootstrapKey: process.env.BOOTSTRAP_KEY || '',
  },

  watchdog: { intervalMs: 90_000, validateActiveMs: 600_000 },
  retention: { logDays: num('LOG_RETENTION_DAYS', 30), pruneEveryMs: 6 * 3600_000 },

  mail: {
    mailGwBaseUrl: 'https://api.mail.gw',
    domainPreference: (process.env.SIGNUP_DOMAIN_PREFERENCE || '')
      .split(',').map((d) => d.trim()).filter(Boolean),
    chain: process.env.MAIL_PROVIDER
      ? [process.env.MAIL_PROVIDER]
      : ['mailfornet', 'mail.gw', 'mail.tm', '1secmail'],
    mailfornetKey: process.env.MAILFORNET_KEY || '',
    mailTmBaseUrl: 'https://api.mail.tm',
    oneSecMailBaseUrl: 'https://www.1secmail.com/api/v1/',
  },

  signup: {
    baseUrl: 'https://unsecureapikeys.com',
    passwordLength: 20,
    maxAttempts: 5,
    trialPollTimeoutMs: num('TRIAL_POLL_TIMEOUT_MS', 240_000),
    trialPollIntervalMs: num('TRIAL_POLL_INTERVAL_MS', 8_000),
  },

  engine: {
    enabled: flag('ENGINE_OFF', false) === false,
    seedSalt: process.env.ENGINE_SEED || 'lorevinci',
    targetWords: num('NARRATIVE_WORDS', 260),
    maxWords: num('NARRATIVE_MAX_WORDS', 420),
    sceneBeatsMin: num('SCENE_BEATS_MIN', 6),
    sceneBeatsMax: num('SCENE_BEATS_MAX', 14),
    passiveTurnsToEscalate: num('PASSIVE_ESCALATE', 2),
    clockTickPerTurn: num('CLOCK_TICK', 1),
    lethality: num('LETHALITY', 3),
    deathSaveTarget: num('DEATH_SAVE_TARGET', 45),
    deathSaves: num('DEATH_SAVES', 3),
    onDeath: process.env.ON_DEATH || 'successor',
    canonMaxInjected: num('CANON_MAX', 40),
    canonMinWeight: num('CANON_MIN_WEIGHT', 2),
    pov: process.env.POV || 'segunda',
    showStateFooter: flag('SHOW_STATE', false),
    antiMeta: flag('ANTI_META', true),
    extractMaxTokens: num('EXTRACT_MAX_TOKENS', 500),
    parallax: flag('PARALLAX', true),
    webEnabled: flag('WEB_OFF', false) === false,
  },

  fallback: { text: process.env.FALLBACK_TEXT || '_(la escena continúa…)_' },
};

export default config;
