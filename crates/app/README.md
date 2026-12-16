# crates/app — shell de escritorio

Aplicación nativa de LoreVinci sobre Tauri 2. Contiene la ventana, el menú
nativo y los comandos IPC (Anexo E del encargo). No contiene lógica de
negocio: el motor es determinista y vive en `crates/engine`, `crates/worldgen`
y `crates/narrator`; la persistencia es `crates/store`; la exportación es
`crates/export`.

## Compilar

```sh
pnpm -C ui install
pnpm -C ui build
cargo build -p lorevinci
```

La interfaz (Svelte 5 + Vite 6) se construye en `ui/dist` antes de compilar:
`tauri::generate_context!` empaqueta ese directorio.

## Reglas

- Ningún comando IPC bloquea el hilo de UI más de 120 ms.
- Ninguna llamada a red desde el motor. La consulta de investigación opcional
  ocurre en la capa de comandos y es prescindible.
- Sin cuentas, sin claves obligatorias, sin telemetría que salga del equipo.
