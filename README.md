## LoreVinci 3.0 — El Circo Digital

Motor de escritura y novela visual con mundo vivo. Cada personaje tiene su propia mente:
percibe solo lo que ve, decide con su tic, recuerda y actúa aunque no estés.

### Arrancar

    cargo run --release -p lv -- gift

Abre http://127.0.0.1:7777

Sin conexión funciona igual en modo plantilla. Para narrativa con modelo, en Ajustes:
base URL compatible OpenAI, modelo y clave. Se guarda en `data/config.json`.

### Modos
- **Estudio** (`/studio`): esquema, capítulos, editor, pulir/tensar/expandir/reescribir, export MD/HTML/EPUB.
- **Función** (`/play`): novela visual, tiradas d100, sugerencias, elenco con mente visible.

### Atajos
    cargo run --release -p lv -- serve --port 7777
    cargo run --release -p lv -- doctor
    cargo test --workspace

Los datos viven en `data/` (ignorado por git). Nada sale de tu máquina salvo las llamadas al modelo que configures.
