# Hydra — FASE 0: Contrato

Objetivo fijo: alguien abre el link → en <10 s está jugando un rol o escribiendo un fanfic,
sin API key, sin instalar nada, sin muros, con animaciones de producción y un motor que no
olvida nada. SPA estática (GitHub Pages / Cloudflare Pages). Sin backend obligatorio.
El motor de rol NO se reescribe: se porta a un Web Worker. Sin resets: memoria jerárquica
en IndexedDB. Ningún error visible: siempre hay un carril siguiente.

---

## 1. Mapa de archivos actual → destino

### 1.1 Se CONSERVAN y se portan al cliente (núcleo del producto)

| Origen | Destino | Nota |
|---|---|---|
| `src/engine/rng.js` | `src/worker/engine/rng.js` | puro, sin cambios |
| `src/engine/dice.js` | `src/worker/engine/dice.js` | puro; `engine/settings.js` → configuración inyectada |
| `src/engine/state.js` | `src/worker/engine/state.js` | puro |
| `src/engine/canon.js` | `src/worker/engine/canon.js` | puro |
| `src/engine/actors.js` | `src/worker/engine/actors.js` | puro |
| `src/engine/world.js` | `src/worker/engine/world.js` | puro |
| `src/engine/arcs.js` | `src/worker/engine/arcs.js` | puro |
| `src/engine/consequences.js` | `src/worker/engine/consequences.js` | puro |
| `src/engine/scene.js` | `src/worker/engine/scene.js` | puro |
| `src/engine/setup.js` | `src/worker/engine/setup.js` | **cambio mínimo**: `Math.random` → `rngFor` (hoy rompe el determinismo) |
| `src/engine/death.js` | `src/worker/engine/death.js` | puro |
| `src/engine/ip.js` | `src/worker/engine/ip.js` | puro (perfiles de obra) |
| `src/engine/style.js` | `src/worker/engine/style.js` | puro |
| `src/engine/repetition.js` | `src/worker/engine/repetition.js` | puro |
| `src/engine/tables.js` | `src/worker/engine/tables.js` | puro |
| `src/engine/director.js` | `src/worker/engine/director.js` | inyección de `complete` (tarea `json`) y `workSheet` por puertos RPC; sale la importación directa de `../upstream.js` y `../web.js` |
| `src/engine/extract.js` | `src/worker/engine/extract.js` | igual: la llamada JSON sale por el puerto `json` del router |
| `src/engine/index.js` | `src/worker/engine/index.js` | fachada del worker |
| `src/engine/visuals.js` | `src/visuals/scene.ts` | `imageUrl` se mantiene (pollinations image con seed) |
| `src/engine/memory.js` *(nuevo)* | `src/memory/pack.ts` | las 4 capas (BIBLIA/ARCO/ESCENA/CANON + L0 literal) |
| `renderer/theme.css` | `src/styles/theme.css` | conservando clases (`.bubble`, `.hp`, `.clock`, `.cursor`, `.stage`) |
| `renderer/motion.css` | `src/styles/motion.css` | idéntico + tokens de easing |
| `renderer/atmosphere.js` | `src/visuals/atmosphere.ts` | canvas de partículas por mood |
| `renderer/ui.js` | `src/components/hooks/*` | `setHp`, `setClock`, `appendMessage`, `refreshVisual`, `bindComposer` → componentes React |
| `docs/CRITERIOS.md` | `docs/CRITERIOS.md` | inmutable; se audita en FASE 7 |
| `test/engine.test.js` | `tests/worker/engine.test.ts` | 11 tests → vitest, sin cambiar aserciones |
| `ATTRIBUTION.md`, `LICENSE` | raíz | inmutables |

### 1.2 Se MUEVEN a `server/` (modo Electron / modo estricto, sin borrar nada)

Todo el proxy Node conserva su valor como app de escritorio y como "modo estricto" con
claves propias. Se mueve tal cual, con su README propio:

`src/index.js`, `src/server.js`, `src/config.js`, `src/logger.js`, `src/util.js`,
`src/store.js`, `src/sessions.js`, `src/memoryManager.js`, `src/summarizer.js`,
`src/keyPool.js`, `src/health.js`, `src/mailProviders.js`, `src/signupDriver.js`,
`src/provisioner.js`, `src/upstream.js`, `src/transport.js`, `src/backends.js`,
`src/sessionFingerprint.js`, `src/fallback.js`, `src/watchdog.js`, `src/web.js`,
`src/autoconfig.js`, `scripts/doctor.js`, `.env.example`.

Regla: `server/` importa el motor desde `src/worker/engine/**` (una sola fuente), nunca una
copia. `package.json` pasa a scripts duales: `dev`/`build`/`test` (SPA) y `server` (proxy).

### 1.3 Se BORRAN o se reemplazan (muertos con la arquitectura nueva)

| Archivo | Por qué |
|---|---|
| `src/upstream.js` (shim) | el transporte vive en `src/net/`; en `server/` queda como alias de `transport.js` |
| `src/engine/circuit.js` | sustituido por `src/net/breaker.ts` (breaker por carril+clave, con `Retry-After`) |
| `src/engine/settings.js` | pasa a ser config inyectada (`src/config/engine.ts`); ya no lee `process.env` |
| `RESET_AT` / ciclo de `memoryManager` | eliminado por diseño: memoria jerárquica sin resets (FASE 3) |
| `renderer/README.md` | su contenido se absorbe en `docs/PLAN_HYDRA.md` y en los estilos |
| `package-lock.json` (actual) | se regenera con Vite 6 + React 19 + TS 5.7 |

### 1.4 Estructura objetivo (árbol nuevo)

```
index.html                     vite.config.ts   tsconfig.json   package.json
public/  manifest.webmanifest  sw.js (precache del shell)
src/
  app/        App.tsx  routes/{Home,Play,Fanfic,Library,Settings,Status}.tsx
  styles/     tokens.css  theme.css  motion.css
  net/        lanes.ts  router.ts  keyring.ts  breaker.ts  quotas.ts  degrade.ts
  net/adapters/ index.ts  puter.ts  openai.ts  gemini.ts  poll.ts  template.ts
  worker/     engine.ts (RPC tipada)  engine/** (motor portado)
  memory/     pack.ts  digests.ts  idb.ts (stores campaigns|turns|canon|digests|keys|assets)
  components/ Composer  StreamBubble  DiceOverlay  CanonLedger  NpcPanel
              ThreatClocks  SceneMap  SessionDiary  ReaderMode  SuggestedActions
  fanfic/     editor  chapters  characters  timeline  export/{md,epub,pdf,campaign}
  visuals/    atmosphere.ts  scene.ts  backgrounds.ts  palette.ts
  audio/      tts.ts  mixer.ts
  lib/        export-import.ts  telemetry.ts  offline.ts  storage.ts
tests/        net/*.test.ts  worker/engine.test.ts  memory.test.ts  export.test.ts
server/       (todo el proxy Node actual)
docs/         CRITERIOS.md  PLAN_HYDRA.md  QA-200.md (FASE 7)
```

---

## 2. Los 12 riesgos técnicos de correr esto 100 % en navegador

1. **CORS desigual entre carriles.** `unsecure`, `llm7`, `airforce`, `zukijourney` pueden
   rechazar el origen de GitHub Pages. Sin sondeo de CORS al arrancar + Worker de Cloudflare
   como puerta, esos carriles mueren silenciosamente. Mitigación: probe por carril en el
   arranque, degradación automática y gateway opcional.

2. **Claves free expuestas en el cliente.** `keyring` vive en localStorage: cualquier visitante
   las lee en DevTools y puede quemarlas. Mitigación: cuota diaria por clave, rotación, claves
   de relleno nunca como base, breaker que absorbe la quema, y la red de seguridad de pago
   (~$30) detrás para cuando importe.

3. **Las cuotas son por IP, no por usuario.** Detrás de NAT/CGNAT (campus, oficina, móvil)
   varios usuarios comparten IP y se reparten los 100/día de pollinations y los límites
   anónimos. La regla "cada usuario trae su cuota" no es absoluta. Mitigación: puter (cuenta
   propia del usuario) como prosa principal y multi-cuenta en el keyring.

4. **Dependencia del SDK de Puter.** Login por popup bloqueado (Safari ITP, bloqueadores,
   iframes), cambios de API o de precios fuera de nuestro control. Mitigación: el primer turno
   nunca depende de puter; degradación silenciosa al siguiente carril.

5. **Endpoints free cambian sin aviso.** Pollinations ya cambió sus reglas el 26-nov-2026;
   llm7/airforce/zukijourney pueden morir o poner captcha de un día para otro. Mitigación:
   12 carriles, breaker con `Retry-After`, telemetría local de salud y runbook de reposición.

6. **Evicción de IndexedDB.** Chrome borra datos de orígenes "sin uso" y Safari aprieta con
   ITP: la partida del usuario puede desaparecer sin que nadie la exporte. Mitigación:
   `navigator.storage.persist()`, export `.json` de campaña siempre a mano, e indicador
   visible de "guardado local".

7. **Worker + RPC: serialización y determinismo.** Mandar canon+ventana+digests en cada turno
   por `postMessage` es caro si no se usan transferibles; y si el motor llama a la red desde
   el worker (`extract`), el diseño se pudre. Mitigación: motor puro síncrono, side-effects
   por eventos RPC, y eliminar `Math.random` de `setup.js` (hoy rompe la reproducibilidad
   que los tests prometen).

8. **Handoff de stream heterogéneo.** Cada adaptador emite distinto (SSE `data:`, `part.text`
   de puter, `parts` de gemini, pollinations a veces sin stream). Reanudar "desde el corte,
   sin repetir" exige offsets estables y una prueba de no-repetición en tests. Riesgo real de
   duplicar o perder párrafos.

9. **Service worker vs. actualizaciones.** Un shell cacheado deja usuarios en una build vieja
   con carriles rotos, y `skipWaiting` a la fuerza rompe streams en curso. Mitigación: precache
   versionado, actualización al cerrar sesión de stream, banner "nueva versión disponible".

10. **Rendimiento en gama baja.** 200+ burbujas en DOM (criterio 199), canvas de partículas,
    fondo generado y streaming simultáneo: riesgo de caer de 60 fps y de CLS durante el
    stream. Mitigación: virtualización del historial, atmósfera pausada al escribir (ya
    previsto en los criterios 189–190), imágenes cacheadas en IndexedDB.

11. **Export EPUB/PDF válido sin herramientas nativas.** `epubcheck` no corre en el navegador
    y el PDF no tiene motor: el DoD "EPUB válido" es fácil de cumplir a medias. Mitigación:
    librería de zip/epub mantenida, test de estructura del contenedor como mínimo verificable,
    y PDF vía hoja de impresión (fallback jsPDF solo si hace falta).

12. **Multi-pestaña sobre la misma campaña.** Dos pestañas escribiendo en IndexedDB sin locks
    corrompen turnos y canon. Mitigación: Web Locks API + BroadcastChannel con aviso "esta
    partida está abierta en otra pestaña", y escrituras de turno idempotentes por `turnId`.

---

## 3. Plan de 7 fases con archivos exactos

### FASE 1 — Esqueleto y shell
**Crea:** `package.json` (Vite 6, React 19, TS 5.7, zustand, idb, vitest), `vite.config.ts`,
`tsconfig.json`, `index.html`, `public/manifest.webmanifest`, `public/sw.js`,
`src/main.tsx`, `src/app/App.tsx`, `src/app/routes/{Home,Play,Fanfic,Library,Settings}.tsx`,
`src/styles/{tokens.css,theme.css,motion.css}`, `src/memory/idb.ts` (stores
campaigns|turns|canon|digests|keys), `src/visuals/atmosphere.ts` (port de
`renderer/atmosphere.js`), `src/components/hooks/{useHp,useClock,useReveal}.ts` (port de
`renderer/ui.js`).
**Mueve a `server/`:** todo el bloque 1.2 de este documento.
**Porta:** `renderer/theme.css` + `motion.css` → `src/styles/` conservando clases.
**DoD:** `npm run build` y `npm test` verdes; PWA instalable; primera pantalla <1.5 s en 3G
rápida; navegación por teclado completa; contraste AA.

### FASE 2 — Núcleo de red
**Crea:** `src/net/lanes.ts`, `src/net/router.ts`, `src/net/keyring.ts`, `src/net/breaker.ts`,
`src/net/quotas.ts`, `src/net/adapters/{index,puter,openai,gemini,poll,template}.ts`,
`src/app/routes/Settings.tsx` (panel `#red`), `src/components/net/{LaneStatus,KeyPaste,KeysImport}.tsx`,
`tests/net/{router,handoff,keyring,breaker}.test.ts`.
**DoD:** tests de router con fetch mockeado para 429, 500, 413, timeout y corte a mitad de
stream — en todos el usuario recibe texto completo y ningún error visible. Primer turno
funcionando sin claves ni login (puter + pollinations + plantilla).

### FASE 3 — Motor en el Worker
**Mueve:** `src/engine/**` → `src/worker/engine/**` (18 módulos del mapa 1.1).
**Crea:** `src/worker/engine.ts` (RPC tipada), `src/worker/rpc.ts`, `src/memory/pack.ts`
(4 capas + asignador de presupuesto), `src/memory/digests.ts` (BIBLIA/ARCO/ESCENA en
background cada 6 turnos por carril `json`), `tests/worker/engine.test.ts` (los 11 tests en
vitest), `tests/memory/pack.test.ts`.
**Cambia:** `setup.js` usa `rngFor`; se elimina `RESET_AT` de `server/` y del plan.
**DoD:** 11 tests verdes + partida simulada de 400 turnos sin pérdida de canon ni de voz de
NPC.

### FASE 4 — Experiencia de rol
**Crea:** `src/components/{Composer,StreamBubble,SuggestedActions,DiceOverlay,CanonLedger,
SceneMap,NpcPanel,ThreatClocks,SessionDiary,ReaderMode}.tsx`, `src/hooks/{useStream,useShortcuts}.ts`,
`src/app/routes/Play.tsx` (montaje completo), `tests/ui/stream-layout.test.ts`.
**Atajos:** Enter envía, Shift+Enter salto, Ctrl+K comandos; `aria-live` en cada bloque narrado.
**DoD:** primer token <2 s con puter; 0 saltos de layout durante el stream.

### FASE 5 — Estudio de fanfic
**Crea:** `src/fanfic/{Editor.tsx,chapters.ts,characters.ts,timeline.ts}`,
`src/fanfic/export/{md,epub,pdf,campaign}.ts`, `src/app/routes/Fanfic.tsx`,
`tests/fanfic/export.test.ts`.
**Acciones:** continuar / reescribir / pulir / reducir / expandir por selección (tarea `prose`).
**DoD:** EPUB estructuralmente válido; ninguna acción pierde texto.

### FASE 6 — Visual y voz
**Crea:** `src/visuals/{backgrounds.ts,palette.ts,portraits.ts}`, `src/audio/{tts.ts,mixer.ts}`
(speechSynthesis + fallback `puter.ai.txt2speech`), cache de imágenes en el store `assets` de
IndexedDB, hooks de paleta por obra (los perfiles ya están en `ip.js`).
**DoD:** 0 bloqueos de render por imagen (todo degradable); imágenes cacheadas; fondo con seed
estable por escena.

### FASE 7 — Robustez y cierre
**Crea:** `src/net/degrade.ts` (6 niveles: completo → mínimo → plantilla), `src/lib/offline.ts`,
`src/lib/export-import.ts`, `src/lib/telemetry.ts` (local, sin red), `src/app/routes/Status.tsx`,
`docs/QA-200.md` (recorrido de los 200 criterios: cumplido o justificado),
`tests/resilience/all-lanes-down.test.ts`.
**DoD:** con TODOS los carriles de red forzados a fallar, la app sigue jugable, guardando y
exportando; `npm run build` y `npm test` verdes.

---

## Prohibiciones permanentes (todas las fases)
Backend obligatorio · login obligatorio · claves del usuario obligatorias · resets por turnos ·
anunciar el modelo en la narración · modales de error que bloqueen · modelos locales
(WebLLM/Ollama) como camino principal.
