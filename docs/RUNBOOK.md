# Runbook

## 1. Dominio catch-all (una vez)
1. Dominio propio en Cloudflare, DNS en Cloudflare.
2. Email Routing → catch-all → Worker `email`.
3. KV namespace `KEYS`; bind como `KV`.
4. Verificar con un correo a `prueba@tudominio` → `link:prueba@tudominio` en KV.

Ningún dominio se vuelve a quemar: cada cuenta usa una dirección nueva del mismo dominio.

## 2. Siembra (reparto 40/60)
- 40 % de claves con presupuesto en cliente (`keyring`), quemables.
- 60 % como secrets del Worker, invisibles al cliente.
- Ritmo humano: 20–60 s entre cuentas (`tools/provision.mjs`).
- Objetivo antes de difundir: **25 unsecure + 12 openrouter + catch-all vivo**.
- Captcha: Playwright con perfil persistente + 2Captcha (~1 $ ≈ 1.000). Chrome real pasa Turnstile sin solver.

## 3. Orden de construcción (no negociable)
1. catch-all + siembra
2. semillas por obra + carril sin cuenta
3. roleplay.system.md + antiRepeat + 20 cánones a mano
4. cadencia L0–L3 encendida
5. muerte con sucesión tal cual

## 4. Salud semanal (cron)
`node tools/health.mjs <key>` → probe de 1 token, purga muertas, resiembra, commit.

## 5. Puertas de CI (las cinco, o no hay release)
build · test · matriz de caos · axe sin críticas · bundle < 350 KB gzip.

## 6. Despliegue
`npm run build` → `dist/` a Cloudflare Pages. El gateway Worker solo para carriles con CORS.

## 7. Runtime Rust (producción)
- `npm start` elige: binario `lv` → `cargo run --release -p lv` → `tools/serve-node.mjs` (fallback Node cero dependencias). Nunca exige `npm install`.
- `cargo test --release` ejecuta la paridad JS↔Rust (fixtures de semillas, d100, frases de plantilla, medidas) y el soak del motor.
- `cargo build --release -p lv` compila sin red (sin crates externos).
- Si el job `rust` de CI falla: `gh run view <id> --log-failed` para el error de compilación; los fixes van a `crates/`.
- El binario se publica como artefacto `lv-linux-x64` y como assets de release (`release.yml`, tags `v*`: Linux, macOS, Windows).
