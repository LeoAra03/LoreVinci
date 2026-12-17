# ui — interfaz de LoreVinci

Svelte 5 + TypeScript + Vite 6. Sin framework de utilidades: los estilos van
con design tokens en `src/styles/`. Estado de UI con runas de Svelte; ninguna
librería de estado externa.

```sh
pnpm install
pnpm dev      # servidor de desarrollo
pnpm build    # produce ui/dist (lo empaqueta Tauri)
pnpm check    # svelte-check
pnpm test     # vitest (contratos de tema, contraste AA, escala de texto)
```

## Sistema de diseño (§8)

- `src/styles/tokens.css` — color, espacio (escala de 4 pasos sobre base 4),
  radio, sombra, tipografía y duración de movimiento.
- `src/styles/themes/` — los seis temas (Circo, Sal, Brasa, Tinta, Bosque,
  Hielo) como documentos del Anexo N, uno por variante clara y oscura.
  Validados en tests: quince tokens y contraste AA en los pares obligatorios.
- `src/styles/typography.css` — serif editorial para prosa, sans de sistema
  para la UI; escala de texto 100–200 % en pasos de 25.
- `src/styles/motion.css` — movimiento con parada bajo
  `prefers-reduced-motion`.

El tema y el modo (claro, oscuro, automático) se eligen por separado. El
editor de temas personalizados valida en vivo, rechaza con mensaje y exporta
e importa JSON del Anexo N. Sin emoji en la interfaz.

Rutas objetivo (encargo §3): Home, Studio, StudioChapter, MundoRol, Play,
Codex, WorldForge, Settings, Library, Import. Componentes y contratos en los
Anexos F y O del encargo.
