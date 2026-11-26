const LEVELS = { debug: 10, info: 20, warn: 30, error: 40, silent: 99 };
const current = LEVELS[(process.env.LOG_LEVEL || 'info').toLowerCase()] ?? LEVELS.info;

const C = {
  reset: '\x1b[0m', dim: '\x1b[2m', red: '\x1b[31m', green: '\x1b[32m',
  yellow: '\x1b[33m', blue: '\x1b[36m', magenta: '\x1b[35m',
};

function stamp() {
  return new Date().toISOString().slice(11, 23);
}

function emit(level, tag, color, msg, extra) {
  if (LEVELS[level] < current) return;
  const head = `${C.dim}${stamp()}${C.reset} ${color}${tag.padEnd(10)}${C.reset}`;
  if (extra !== undefined) {
    console.log(`${head} ${msg}`, typeof extra === 'object' ? extra : `${C.dim}${extra}${C.reset}`);
  } else {
    console.log(`${head} ${msg}`);
  }
}

export const log = {
  debug: (tag, msg, extra) => emit('debug', tag, C.dim, msg, extra),
  info: (tag, msg, extra) => emit('info', tag, C.blue, msg, extra),
  warn: (tag, msg, extra) => emit('warn', tag, C.yellow, msg, extra),
  error: (tag, msg, extra) => emit('error', tag, C.red, msg, extra),
  ok: (tag, msg, extra) => emit('info', tag, C.green, msg, extra),
  swap: (msg, extra) => emit('info', 'HOT-SWAP', C.magenta, msg, extra),
  account: (msg, extra) => emit('info', 'ACCOUNT', C.green, msg, extra),
};

export default log;
