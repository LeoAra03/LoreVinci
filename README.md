# LoreVinci

**Historias de rol que te recuerdan.**

SPA estática, sin servidor propio, sin cuenta y sin configuración: un link, y en menos de 10 segundos estás dentro de una escena de rol con dados a la vista, un motor que no olvida y una muerte que deja heredero. El juego entero vive en tu navegador (IndexedDB); los carriles de IA en vivo son opcionales y enchufables.

## Arranque

```
npm start          # http://localhost:8080 — sin npm install
./bin/lv serve     # runtime Rust: sin Node, sin npm, sin instalación
npm run doctor     # diagnóstico (con Node instalado)
```

**`npm start` no exige `npm install`**: usa el binario Rust (`bin/lv`, `target/release/lv` o el de las releases); si falta, lo compila con cargo; y si no hay toolchain, cae al servidor Node sin dependencias (`tools/serve-node.mjs`). Cualquier computador —incluidas las de gama baja— arranca sin el ecosistema npm.

Primera partida sin claves: **plantilla** (procedural, siempre jugable). Para carril en vivo: botón **Motor** → pega una clave de OpenRouter/OpenAI/Groq. Las semillas se regeneran con `npm run seed <obra> <clave>`.

## Qué es esto

| Pieza | Qué hace |
|---|---|
| `index.html` + `sw.js` | Shell precacheado, instalable, juega sin red |
| `js/engine/` | Motor en Web Worker: d100 por semilla, canon, NPC con agenda, relojes, arcos de 5 actos, muerte con sucesor, memoria L0–L3 |
| `js/net/` | Router con puntuación por tarea, breaker, keyring con presupuesto diario, handoff sin pérdida de texto |
| `js/net/adapters/` | openrouter · openai · groq · ollama · puter · plantilla |
| `js/ui/` | VN (mood, grano, viñeta), composer, sugerencias, diales, códice, muerte, TTS por NPC, accesibilidad |
| `js/antiRepeat.js` | Medición real de repetición: aperturas, trigramas, preguntas, meta |
| `prompts/` | Contrato del Narrador + 7 exemplars de tono + extracción, digests, sugerencias, fichas, libro |
| `seeds/` | 7 obras sembradas: JJK, DBZ, Seiya, Digimon, Pokémon, Bleach y El Archivo de Sal |
| `workers/` | Gateway (solo carriles con CORS) y Email (catch-all → KV) |
| `tools/` | build, budget, doctor, health, seed, provision, axe |
| `docs/` | RUNBOOK · CRITERIOS (200, reconciliados) · KEYSPLIT |

## Las cinco puertas (CI)

`build` · `test` · `matriz de caos` · `axe sin críticas` · `bundle < 350 KB gzip`. Sin las cinco en verde no hay release.

```
npm test          # motor + caos + soak
npm run chaos     # matriz 8 escenarios
npm run soak      # 400 turnos
npm run build && npm run budget
```

## Despliegue

`npm run build` → `dist/` a Cloudflare Pages. El Worker de correo (catch-all) y el gateway son opcionales; ver `docs/RUNBOOK.md`. Antes de difundir el link: **25 claves unsecure + 12 openrouter + catch-all vivo** (ver `docs/KEYSPLIT.md`).

## Port Rust (runtime de producción)

El motor vive dos veces con **el mismo contrato**: `js/` (referencia) y `crates/lv-engine/`
(Rust, cero dependencias, sin `unsafe`). Un binario de pocos MB reemplaza al ecosistema
npm en máquinas modestas. El de Linux es **estático (musl)**: corre en cualquier distro,
sin exigir una glibc nueva.

```
cargo build --release -p lv   # compila sin descargar crates
target/release/lv serve       # sirve la SPA en :8080 / $PORT
target/release/lv build       # genera dist/ (como tools/build.mjs)
target/release/lv doctor      # comprobaciones de integridad
target/release/lv budget      # ≤ 350 KB gzip
target/release/lv test        # end-to-end: tirada, canon, muerte
```

| Módulo Rust | Réplica JS | Garantía |
|---|---|---|
| `rng.rs` | `js/lib/rng.js` | xmur3 + mulberry32 + d100: mismas tiradas por semilla |
| `template.rs` | `js/net/adapters/template.js` | mismas frases de plantilla |
| `anti_repeat.rs` | `js/antiRepeat.js` | misma puntuación, aperturas y trigramas |
| `death.rs` | `js/death.js` | epíteto 110–130 palabras, sucesor, deuda |
| `arcs.rs` `canon.rs` `memory.rs` | `js/arcs.js` `js/canon.js` `js/memory.js` | mismos umbrales y estados |

La paridad se fija con fixtures generados por el motor JS y se verifica en cada CI
(`cargo test`, job `rust`). Las releases adjuntan binarios Linux/macOS/Windows.

Sin login obligatorio · sin backend propio · sin resets por turnos · sin anunciar el modelo · sin modales que bloqueen · el canon manda sobre la memoria del modelo · la partida entera se puede exportar firmada.
