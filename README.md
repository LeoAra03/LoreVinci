# LoreVinci

Proxy local compatible con OpenAI que mantiene una partida de rol viva indefinidamente:
cuenta turnos, guarda el historial completo, comprime memoria en el turno 250,
aprovisiona credenciales nuevas en segundo plano y cambia de clave en caliente.
Incluye un **motor de rol** con dados del motor, canon, NPCs con agenda, relojes
de trama, muerte real con sucesor, y un kit visual con paleta por género.

## 1. Arranque

```bash
cp .env.example .env      # rellena MAILFORNET_KEY y PROXY_TOKEN si aplica
npm install
npm run doctor
npm start
```

En LoreVinci (o cualquier cliente OpenAI): Base URL `http://127.0.0.1:<puerto>/v1`
(el puerto se imprime al arrancar; fija `PORT=8787` si lo quieres fijo),
modelo `uncensored`, API key = `PROXY_TOKEN` (vacío = sin auth).
Manda `X-Session-Id` con el id de partida para que cada campaña tenga su propio
contador, log, resumen y estado de motor.

### Embebido en Electron

```js
import { startContinuity } from './lorevinci-continuity/src/index.js';
const { url, port } = await startContinuity(); // dentro de app.whenReady()
```

## 2. Estructura

```
src/index.js            arranque, startContinuity(), watchdog, poda de logs
src/config.js           configuración consolidada (única fuente de verdad)
src/logger.js           log estructurado con niveles
src/util.js             mutex, atomicidad, estimación de tokens, sleep
src/store.js            JSON atómico + JSONL append-only + poda
src/sessions.js         registro de sesiones y ventana activa
src/memoryManager.js    contador de turnos, volcado, disparadores
src/summarizer.js       resumen de continuidad (llamada silenciosa)
src/keyPool.js          pool ACTIVE/READY/EXHAUSTED + hot-swap
src/health.js           validación de clave (max_tokens=1)
src/mailProviders.js    mail.tm / 1secmail / mailfornet (cadena)
src/signupDriver.js     registro + reclamo de crédito + extracción de key
src/provisioner.js      worker asíncrono en segundo plano
src/upstream.js         cliente upstream con clasificación de errores + cortacircuitos
src/sessionFingerprint.js  identidad de partida por huella o cabecera
src/fallback.js         respuesta de emergencia compatible OpenAI
src/watchdog.js         vigilancia periódica del pool
src/web.js              fichas canónicas de obras (Jikan, caché 7 días)
src/server.js           API OpenAI-compatible + endpoints de administración
src/engine/             motor de rol (dados, canon, actores, mundo, arcos,
                        escenas, muerte, extracción de estado, estilo, IP/obras,
                        visuales, cortacircuitos)
scripts/doctor.js       diagnóstico previo
test/engine.test.js     tests del motor (reproducibilidad, canon, muerte…)
renderer/               kit visual (theme, motion, atmósfera, ui)
docs/CRITERIOS.md       estándar de calidad de 200 criterios
```

## 3. Endpoints

| Método | Ruta | Uso |
|---|---|---|
| POST | `/v1/chat/completions` | chat (stream y no-stream) |
| GET | `/v1/models` | compatibilidad SDK |
| GET | `/v1/scene-visual` | paleta, mood y prompt visual de la escena |
| GET | `/health` | liveness |
| GET | `/admin/state` | pool + sesiones + worker |
| POST | `/admin/provision` | fuerza aprovisionamiento |
| GET | `/admin/sessions/:id` | estado de sesión (incluye estado del motor) |
| POST | `/admin/sessions/:id/reset` | reset manual (volcado + resumen + swap) |

## 4. Umbrales

- 200 turnos → el provisionador arranca en segundo plano (invisible).
- 250 turnos → volcado + resumen + swap + ventana reconstruida.
- 402/429 upstream → swap inmediato y reenvío de la misma petición.
- 401/403 → la clave se marca INVALID y se promociona el standby.

Todo configurable en `.env`.

## 5. Motor de rol

- **Dados del motor**: las acciones arriesgadas se resuelven con d100 reproducible
  por semilla; el modelo solo narra el grado (crítico / éxito / parcial / fallo / pifia).
- **Canon ledger**: hechos con peso y supersesión; sobrevive a los resets porque es JSON.
- **NPCs con agenda, miedo, secreto y voz propia**; actúan fuera de escena.
- **Relojes de amenaza/oportunidad** y tiempo que corre aunque el jugador no actúe.
- **Muerte real**: HP mecánico, tiradas de muerte, tres fallos = muerte, epílogo
  obligatorio y sucesor que hereda deudas (no objetos).
- **Estructura a 200 h**: 5 actos × 6–8 beats, semillas sembradas y pagadas 1–2 actos después.
- **Obras y parodia**: detección por alias (JJK, DBZ, Saint Seiya, Digimon, Pokémon,
  Bleach), ficha canónica desde internet y modo parodia/cruce.

## 6. Calidad

`npm test` debe dar 11/11. El estándar completo (200 criterios: rol, mecánica,
muerte, narrativa, personajes, canon, ritmo, UI, animación, accesibilidad) vive
en `docs/CRITERIOS.md`: 91 los impone el motor, 54 el prompt, 40 CSS/JS y 15 de proceso.

Antes de publicar: una partida de 30 turnos con `SHOW_STATE=1` para confirmar que
el extractor mide bien el daño y los relojes; después lo apagas.
