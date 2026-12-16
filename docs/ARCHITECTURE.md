# Arquitectura de LoreVinci 4.0

Este documento materializa los apartados 2, 3 y 5 del encargo de LoreVinci
4.0, más las decisiones de implementación tomadas al cerrar la primera
sesión. `docs/CRITERIOS.md` es contrato, no documentación; los Anexos A–X
del encargo complementan este documento con el mismo nivel de obligatoriedad.

---

## 1. Arquitectura objetivo

| Capa | Tecnología |
|---|---|
| Shell de escritorio | Tauri 2 |
| Backend | Rust estable, crates del workspace |
| UI | Svelte 5 + TypeScript + Vite 6 |
| Estilos | CSS propio con design tokens. Sin framework de utilidades |
| Persistencia | SQLite embebido (`rusqlite`, feature `bundled`) + FTS5 |
| Estado de UI | Stores de Svelte con runas. Sin librería de estado externa |
| Gráficos de mundo | SVG generado en Rust, sin canvas pesado |
| Audio | WebAudio + `speechSynthesis`; sin assets externos obligatorios |
| Exportación | `epub-builder` o `rbook`, OOXML propio, impresión CSS para PDF |
| HTTP opcional | `ureq` o `reqwest` con `rustls` (sin OpenSSL) |

Regla de frontera: el motor (`engine`, `worldgen`, `narrator`) no conoce la
UI, ni SQLite, ni la red. Recibe un `&mut Run` y un `Rng`, devuelve eventos.
Todo efecto lateral ocurre en la capa de comandos.

Regla de determinismo: misma semilla + mismas entradas = mismo resultado,
byte a byte, en las tres plataformas. Toda función aleatoria toma un `Rng`
inyectado, nunca `thread_rng`.

---

## 2. Árbol de destino

```
Cargo.toml                       workspace con TODOS los crates
crates/
  engine/        rng, dice, bands, adapt, arcs, anti_repeat, death, canon,
                 mind, scene, combat, progression, economy, relations, gods
  worldgen/      topic, research, ontology, geography, history, factions,
                 lexicon, seal
  narrator/      grammar, slots, banks/, voice, sensory, hooks, render
  store/         schema, migrations, projects, runs, canon, fts
  export/        md, html, docx, epub, pdf, json_project
  cli/           serve, doctor, export, import, seed, bench
  app/           Tauri: commands, windows, updater, dialogs, menu
ui/
  src/routes/    Home, Studio, StudioChapter, MundoRol, Play, Codex,
                 WorldForge, Settings, Library, Import
  src/components/  Editor, Outline, Bible, Timeline, CharacterCard,
                 RelationGraph, CoherencePanel, Suggestions, Composer,
                 DiceTray, ZoneMap, PartyPanel, ClockBar, ReputationMatrix,
                 ThemePicker, FocusMode
  src/lib/       ipc, storage, shortcuts, a11y, tts, theme, measure
  src/styles/    tokens.css, themes/, typography.css, motion.css
assets/          icons, fonts (subset), lexicon/, corpus/
migrations/      0001_init.sql, ...
docs/            CRITERIOS.md (intacto), ARCHITECTURE.md, ENGINE.md,
                 WORLDGEN.md, QA-400.md, CONTRIBUTING.md
tests/           parity/, golden/, soak/, fuzz/, a11y/
```

Estado actual tras la primera sesión (§19 del encargo):

| Punto del árbol | Estado |
|---|---|
| `crates/engine` | Migra de `lv-engine` con paridad (tests `parity.rs` y `engine.rs`) |
| `crates/cli` | Migra del binario `lv` 3.0 (serve, gift, doctor, setup, uninstall, import, export, version) |
| `crates/app` | Shell Tauri 2: ventana, menú nativo y comandos IPC del Anexo E sobre `store` (F1c) |
| `crates/store` | F1c: SQLite (`rusqlite` bundled, FTS5), migraciones del Anexo A, documento atómico, copias con rotación de cinco, export/import con verificación SHA-256 |
| `crates/{worldgen,narrator,export}` | Creados con README y test trivial |
| `ui/` | Sistema de diseño F1b: tokens, seis temas (claro y oscuro), editor de temas con validación AA, escala de texto y shell con navegación |
| `crates/core` | Sigue existiendo (motor 3.0); sus módulos se portan a `engine` en F1 |

Pendiente de consolidación, en este orden:

1. Portar `core/{model,mind,canon,scene}` a `crates/engine` y `core/book` a
   `engine/book` + `export`, según la tabla de decisión del encargo (§4).
   Sustituir `core/{prose,presets}` por `narrator` y `worldgen`.
2. Portar `cli/src/export.rs` (zip y EPUB) a `crates/export`.
3. Sustituir la persistencia JSON de `cli/src/store.rs` por `crates/store`
   con SQLite y las migraciones del Anexo A.
4. Congelar `js/` como fuente de fixtures: generar `tests/parity/fixtures/`
   (2 000 pares semilla-salida, Anexo R) y solo entonces retirar el runtime
   JS de la raíz junto con `index.html`, `css/`, `static/`, `sw.js`,
   `manifest.webmanifest`, `vite.config.js` y `tools/*.mjs` (reescritos como
   subcomandos del CLI). Retirar antes las fixtures rompería la paridad sin
   actualizarla, prohibido por las reglas de trabajo (§15).
5. Sustituir `crates/cli/assets` (UI 3.0 embebida) por la UI de `ui/` cuando
   las rutas y componentes cubran la paridad funcional.
6. `workers/` se conserva solo como referencia documentada.

---

## 3. Núcleo determinista

### 3.1 Azar

`Rng::from_str(seed)` con xmur3 + mulberry32, 32 bits, envolvente. Semilla
por turno: `"{run_id}:{turn}:{salt}"`. Métodos: `next_u32`, `f64`, `range(n)`,
`chance(p)`, `pick`, `d100`, `shuffle`, `fork(salt)`. Prohibido
`Math.random`, `SystemTime` o `rand` dentro del motor.

### 3.2 Motor de dados

La dificultad es oculta. El jugador ve la clase de riesgo y, tras resolver,
la narración. Modo `mesa` opcional revela números.

```
DC = clamp( base(clase) + Δtier + estado + entorno + fatiga + sobreconfianza - apoyo, 5, 95 )

base: trivial 20 · fácil 35 · normal 50 · difícil 65 · heroico 80 · imposible 92
Δtier: +8 por rango del reto por encima del personaje, -8 por debajo
estado: +6 por herida leve, +14 por herida grave, +10 por estado alterado
entorno: +8 sin luz, +5 terreno inestable, -8 cobertura total, -5 altura
fatiga: +1 por cada 10 de stamina perdida
sobreconfianza: +5 si el personaje no ha fallado en 6 turnos y la clase es
  difícil o superior
apoyo: -4 por aliado en escena que actúe a favor, máximo -12
```

Tirada: `d100` roll-under. Ventaja: dos dados, se queda el menor.
Desventaja: el mayor.

Bandas por margen `m = DC - dado`:

- `m >= 25` o dado `<= 5` → crítico
- `m >= 0` → éxito
- `m >= -12` → parcial
- `m >= -24` → fallo
- `m <= -25` o dado `>= 96` → pifia

Consecuencias obligatorias: el crítico produce efecto imposible, testigo y
ganancia de título potencial; la pifia rompe un objeto, activa un reloj
enemigo o hace sufrir a un aliado (nunca solo «fallaste»); el parcial
consigue el objetivo con coste concreto y registrado. Toda tirada escribe en
el ledger de hechos con su margen. El DC mínimo es 5 incluso para rango S:
la incertidumbre es constante.

### 3.3 Progresión isekai

Seis rangos (E, D, C, B, A, S) con aura, reacción de NPC y techo de
habilidad propios. Habilidades por uso: `umbral = round(10 * (nivel + 1)^1.6)`,
subida notificada por el Sistema del Mundo, decaimiento por abandono,
pasivas por exposición sostenida, títulos por ledger con apodo que la
población usa de verdad. Sinergias por grafo de dominios con tabla de 40
parejas: el sistema premia el ingenio declarado y coherente con las leyes
del mundo aunque las estadísticas no lo respalden.

### 3.4 Gremios, reputación y apodos

Matriz `faccion × personaje` en -100..100 con propagación por alianzas.
Tablón de contratos con competencia simulada: si el jugador tarda, otro
grupo toma el contrato y desaparece con su nombre. Apodos orgánicos a partir
de cinco actos del mismo tipo de resolución. Compañeros con clase, lealtad,
deseos y valores: pueden discutir, enamorarse, traicionar o sacrificarse.

### 3.5 Combate táctico

Mapa de zonas en grafo (cobertura, altura, peligro, iluminación), sin
rejilla. 3 puntos de acción por turno, stamina y maná separados. Daño
localizado en seis partes con penalización propia. Estados: sangrado,
aturdido, derribado, cegado, ensordecido, envenenado, agotado, aterrado.
IA enemiga por política (manada, hostigador, bruto, lanzador, lider) y
entorno interactivo (humo, lluvia, barro, fuego, altura).

### 3.6 Vida cotidiana

Propiedades con impuestos y mantenimiento, negocios con personal e
incidentes, relaciones en tres ejes (confianza, atracción, respeto) con
cinco etapas de cortejo y puertas de coherencia (sin botón de enamorar),
secretos descifrables por acumulación de fragmentos, dioses con medidor de
atención y bendiciones o maldiciones según conducta registrada.

### 3.7 Bucle de turno (obligatorio, en este orden)

```
1. Intención      clasificar: diálogo | combate | exploración | habilidad |
                  social | gestión
2. Reglas         comprobar recursos, estados y leyes; calcular DC; tirar si
                  hay riesgo
3. Mundo          avanzar relojes, mover ausentes, propagar rumores,
                  actualizar facciones
4. Canon          escribir hechos, comprobar contradicciones, actualizar
                  ledger y títulos
5. Narración      componer escena, mostrar consecuencias, cerrar con gancho
```

Un turno = una acción. Sin doble envío. Partida cerrada no se reabre.

### 3.8 Narrador procedural

Esqueleto por gramática de escena, bancos TOML tipados (12 bancos, Anexo B),
voz por NPC y medidor con regeneración acotada (una recomposición máxima,
nunca visible). Presupuesto y umbrales en el Anexo G. Si hay endpoint
externo configurado, su texto sustituye a la prosa y pasa por el mismo
medidor; el estado lo calcula siempre el motor.

### 3.9 Superficie del motor

`TurnInput`, `Intent`, `TurnOutput`, `Roll`, `EngineError` y las funciones
`classify`, `resolve`, `advance_clocks`, `check_canon`, `awaken_skills`,
`resolve_death`, con los rasgos `Narrator` y `WorldSource`, según el Anexo D.
Invariantes comprobables: `resolve` no hace I/O, muta el estado solo a
través del `TurnOutput` aplicado por el llamador, el `rng` es el único
origen de azar y todo error es recuperable salvo `SealedProject`.

---

## 4. Decisiones y desviaciones

1. **Ramas.** El entorno de trabajo ejecuta una sola rama de sesión; no se
   crean ramas por fase. Todo el trabajo entra en la rama de sesión y cada
   fase abre su PR desde ella con el DoD pegado.
2. **Ubicación del modo servidor.** El árbol (§3, cerrado) asigna `serve` al
   CLI; la tabla de decisión (§4) apuntaba a `app/src/server.rs`. Prevalece
   el árbol: el servidor de demostración vive en `crates/cli` (subcomando
   `serve`) hasta que la build web opcional del Anexo S lo reclame.
3. **Formato y linter.** El Anexo P exige `cargo fmt --check` y
   `clippy -D warnings`. El entorno no tiene toolchain local, de modo que
   habilitar ambas puertas ahora garantizaría CI en rojo sin valor. Se
   habilitan tras la primera pasada de `cargo fmt` en CI, dentro de F1.
4. **Dependencias nuevas.** `tauri`/`tauri-build` (MIT o Apache-2.0) y las
   dev de `ui/` (MIT) se anotan en `ATTRIBUTION.md` en el mismo commit que
   se añaden, según la regla de trabajo.
5. **Borrados.** Solo se retiraron duplicados y stubs sin referencias
   (`crates/{web,mind,author,rng,llm,lv}`), sustituidos por el árbol nuevo.
   El runtime JS de la raíz se retira cuando existan sus fixtures de paridad
   (regla §15: la paridad no se rompe sin actualizar fixtures).
6. **Temas y modo.** El Anexo N define el documento de tema (un modo, quince
   tokens) y §8 pide «modo claro, oscuro y automático por separado del tema».
   Lectura aplicada: cada tema integrado es una familia con variante clara y
   oscura (los seis cumplen el contrato en ambas variantes); el modo se elige
   aparte. Un tema personalizado es un documento del Anexo N y fija su modo.
   Los seis pares de contraste obligatorios se validan en tests y en vivo en
   el editor, que rechaza con mensaje (Anexo N).
7. **Persistencia de la apariencia.** El tema, el modo, la escala y los temas
   personalizados se guardan en la tabla `setting` (clave `apariencia`) vía
   `setting.set`, con espejo local para pintar al instante y `syncFromStore`
   al arrancar (cumplido en F1c). Sin shell conectado, el espejo es un no-op.
8. **Persistencia de las obras (F1c).** `crates/store` no depende de
   `lv-core`: guarda el documento de la obra como JSON canónico (claves
   ordenadas), firmado con SHA-256 propio (sin dependencias); las tablas
   relacionales del Anexo A guardan metadatos, canon, hechos, copias y
   registro. Escritura atómica (`.tmp` + renombrar), borrado suave y rotación
   de cinco copias. Los PRAGMA del Anexo A viven en la capa de conexión, no
   en las migraciones (una migración no puede cambiar el modo de journal
   dentro de su transacción). Identificadores de texto con marca de tiempo
   ordenable; nunca `thread_rng`. El CLI conserva su `data/` propio; el shell
   usa el directorio de datos de la aplicación (cada binario, su ámbito).
