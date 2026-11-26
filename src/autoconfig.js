import net from 'node:net';
import crypto from 'node:crypto';
import config from './config.js';

/**
 * Elige un puerto libre: respeta PORT si está fijado y está libre;
 * si no, deja que el SO asigne uno.
 */
export function freePort(preferred = config.port) {
  return new Promise((resolve, reject) => {
    const tryListen = (port, allowFallback) => {
      const server = net.createServer();
      server.unref();
      server.once('error', (error) => {
        if (allowFallback && port) return tryListen(0, false);
        reject(error);
      });
      server.listen(port, '127.0.0.1', () => {
        const { port: free } = server.address();
        server.close(() => resolve(free));
      });
    };
    tryListen(preferred || 0, true);
  });
}

/** Token efímero por arranque: cada ejecución usa el suyo. */
export function ephemeralToken() {
  return crypto.randomBytes(24).toString('base64url');
}
