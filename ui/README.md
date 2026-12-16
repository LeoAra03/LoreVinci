# ui — interfaz de LoreVinci

Svelte 5 + TypeScript + Vite 6. Sin framework de utilidades: los estilos van
con design tokens en `src/styles/`. Estado de UI con runas de Svelte; ninguna
librería de estado externa.

```sh
pnpm install
pnpm dev      # servidor de desarrollo
pnpm build    # produce ui/dist (lo empaqueta Tauri)
pnpm check    # svelte-check
```

Rutas objetivo (encargo §3): Home, Studio, StudioChapter, MundoRol, Play,
Codex, WorldForge, Settings, Library, Import. Componentes y contratos en los
Anexos F y O del encargo. Sin emoji en la interfaz.
