## Dependencias de compilación

- Tauri 2 (`tauri`, `tauri-build`) — Apache-2.0 / MIT. Shell de escritorio.
- Svelte 5 — MIT. Interfaz (`ui/`).
- Vite 6 y `@sveltejs/vite-plugin-svelte` — MIT. Construcción de la interfaz.
- TypeScript — Apache-2.0. Tipos de la interfaz.
- `svelte-check` — MIT. Comprobación estática de la interfaz.
- `serde`, `serde_json` — MIT o Apache-2.0. Serialización en el CLI y en los
  comandos del shell.
- `rusqlite` (bundled) — MIT. Base de datos embebida del shell de escritorio.
- SQLite (amalgamación incluida por `rusqlite/bundled`) — de dominio público.
- `@tauri-apps/api` — MIT o Apache-2.0. Puente IPC de la interfaz.
- `toml` — MIT o Apache-2.0. Lectura de los bancos de texto (Anexo B).
- `vitest` — MIT. Pruebas de la interfaz.
- `epub-builder` o `rbook`, `ureq` o `reqwest` con `rustls` — pendientes de
  incorporar en fases posteriores; se anotan aquí en el mismo commit que se
  añadan.

## Inspiración visual (MIT / libre)
- Animista — keyframes de entrada y shake.
- Hover.css — patrones de elevación en hover.
- ReactBits, Aceternity UI — patrones de superficie y spotlight (reimplementados sin dependencias).
- aidesigner.ai, animatedbackgrounds.me — referencia de fondos atmosféricos.

## Datos de obras
- Jikan (MyAnimeList) para fichas canónicas, caché 7 días.
- Las obras citadas pertenecen a sus titulares; el juego no las reproduce literalmente.
