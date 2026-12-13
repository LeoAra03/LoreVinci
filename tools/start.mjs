#!/usr/bin/env node
// Lanzador de LoreVinci: prioriza el binario Rust (mínima memoria, cero
// instalación), luego lo compila con cargo si hace falta, y si no hay
// toolchain cae al servidor Node sin dependencias. Funciona sin `npm install`.

import { spawn, spawnSync } from 'node:child_process';
import { existsSync, statSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import path from 'node:path';

const root = path.dirname(path.dirname(fileURLToPath(import.meta.url)));
const args = process.argv.slice(2);
const cmd = args[0] === 'serve' || !args[0] ? 'serve' : args[0];
const rest = args[0] === 'serve' ? args.slice(1) : args;

const candidates = process.platform === 'win32'
  ? ['target/release/lv.exe', 'target/debug/lv.exe', 'bin/lv.exe']
  : ['target/release/lv', 'target/debug/lv', 'bin/lv', 'bin/lv-linux-x64', 'bin/lv-macos-x64', 'bin/lv-macos-arm64'];

const bin = candidates
  .map((p) => path.join(root, p))
  .find((p) => existsSync(p) && statSync(p).isFile());

if (bin) {
  console.log(`[lorevinci] binario Rust: ${path.relative(root, bin)}`);
  const r = spawn(bin, [cmd, ...rest], { stdio: 'inherit', cwd: root });
  r.on('exit', (code) => process.exit(code ?? 0));
} else if (spawnSync('cargo', ['--version'], { stdio: 'ignore' }).status === 0) {
  console.log('[lorevinci] compilando binario Rust (una sola vez, cero dependencias)…');
  const r = spawn('cargo', ['run', '--release', '-p', 'lv', '--', cmd, ...rest], {
    stdio: 'inherit',
    cwd: root,
  });
  r.on('exit', (code) => process.exit(code ?? 0));
} else {
  if (cmd !== 'serve') {
    console.error('[lorevinci] sin binario Rust ni cargo: solo el modo serve tiene fallback Node.');
    console.error('  Instala Rust (rustup.rs) o descarga el binario de la última release.');
    process.exit(1);
  }
  console.log('[lorevinci] fallback Node (sin dependencias). Para el binario Rust: rustup.rs');
  const r = spawn(process.execPath, [path.join(root, 'tools', 'serve-node.mjs'), ...rest], {
    stdio: 'inherit',
    cwd: root,
  });
  r.on('exit', (code) => process.exit(code ?? 0));
}
