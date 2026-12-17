## LoreVinci — El Circo Digital

Aplicación de escritorio para fanfics largos y para MundoRol (novela visual +
RPG táctico + mundo vivo). Todo el estado, la narración y el azar son
procedurales y deterministas en Rust: ningún turno necesita red ni ningún
LLM. Un endpoint compatible OpenAI es una mejora opcional, nunca un requisito.

### Estructura (4.0)

    crates/engine     núcleo determinista (rng, dados, arcos, plantilla, muerte)
    crates/worldgen   compilador de mundos (tópico → mundo sellado)
    crates/narrator   narrador procedural (gramática, bancos, voces, medidor)
    crates/store      persistencia (SQLite con FTS5)
    crates/export     Markdown, HTML, DOCX, EPUB 3, PDF, JSON de proyecto
    crates/cli        binario lv: serve, gift, doctor, setup, uninstall, export
    crates/app        shell de escritorio (Tauri 2)
    ui/               interfaz (Svelte 5 + TypeScript + Vite 6)

Documentación de arquitectura en `docs/ARCHITECTURE.md`; los criterios de
aceptación en `docs/CRITERIOS.md` son contrato.

### Escritorio

    pnpm -C ui install && pnpm -C ui build
    cargo run -p lorevinci

### CLI (servidor local y demo web)

    cargo run --release -p lv -- gift

Abre http://127.0.0.1:7777

Sin conexión funciona igual en modo plantilla. Para narrativa con modelo, en Ajustes:
base URL compatible OpenAI, modelo y clave. Se guarda en `data/config.json`.

### Instalación con acceso directo

    cargo run --release -p lv -- setup

Copia el binario a una carpeta de tu perfil, crea el acceso directo (menú y
escritorio), un lanzador con los datos junto a la instalación y el enlace de
PATH. Sin privilegios de administrador. Funciona igual con el binario de las
releases: `lv setup`.

Desinstalación sin dejar rastro (accesos, PATH, binario y datos):

    cargo run --release -p lv -- uninstall

Para conservar tus proyectos: `lv uninstall --keep-data` (te dice dónde quedan).

### Modos
- **Estudio** (`/studio`): esquema, capítulos, editor, pulir/tensar/expandir/reescribir, export MD/HTML/EPUB.
- **Función** (`/play`): novela visual, tiradas d100, sugerencias, elenco con mente visible.

### Atajos
    cargo run --release -p lv -- serve --port 7777
    cargo run --release -p lv -- doctor
    cargo test --workspace

Los datos viven en `data/` (ignorado por git). Nada sale de tu máquina salvo las llamadas al modelo que configures.
