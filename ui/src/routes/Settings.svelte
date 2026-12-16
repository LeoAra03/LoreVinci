<script lang="ts">
  import ThemeEditor from "../components/ThemeEditor.svelte";
  import ThemePicker from "../components/ThemePicker.svelte";
  import {
    BUILTIN_THEMES,
    type ThemeContract,
  } from "../lib/theme";
  import {
    currentContract,
    removeCustomTheme,
    saveCustomTheme,
    scaleDown,
    scaleUp,
    settings,
    setMode,
    setScale,
    setTheme,
  } from "../lib/settings.svelte";
  import { SCALE_MAX, SCALE_MIN } from "../lib/textscale";

  let editorBase = $state<ThemeContract | null>(null);
  let editorOpen = $state(false);

  const customActive = $derived(settings.themeId.startsWith("custom:"));

  function openEditor(theme: ThemeContract | null): void {
    const base = theme ?? currentContract();
    if (!base) return;
    editorBase = theme
      ? structuredClone(theme)
      : {
          ...structuredClone(base),
          id: `custom-${Date.now().toString(36)}`,
          name: "Mi tema",
        };
    editorOpen = true;
  }

  function saveTheme(theme: ThemeContract): void {
    saveCustomTheme(theme);
    editorOpen = false;
  }
</script>

<section aria-labelledby="apariencia-title">
  <h1 id="apariencia-title">Ajustes</h1>
  <h2>Apariencia</h2>
  <p class="small">
    El tema define la paleta; el modo (claro, oscuro o automático) se elige
    aparte. Con un tema personalizado activo, el modo lo fija ese tema.
  </p>

  <div class="controls" role="group" aria-label="Modo de la interfaz">
    <button
      type="button"
      aria-pressed={settings.mode === "light"}
      disabled={customActive}
      onclick={() => setMode("light")}
    >
      Claro
    </button>
    <button
      type="button"
      aria-pressed={settings.mode === "dark"}
      disabled={customActive}
      onclick={() => setMode("dark")}
    >
      Oscuro
    </button>
    <button
      type="button"
      aria-pressed={settings.mode === "auto"}
      disabled={customActive}
      onclick={() => setMode("auto")}
    >
      Automático
    </button>
    {#if customActive}
      <span class="small">El tema personalizado activo fija su propio modo.</span>
    {/if}
  </div>

  <ThemePicker
    themes={BUILTIN_THEMES}
    custom={settings.customThemes}
    activeId={settings.themeId}
    onapply={setTheme}
    onedit={openEditor}
    onremove={removeCustomTheme}
  />

  <h2>Tamaño del texto</h2>
  <div class="controls" role="group" aria-label="Tamaño del texto">
    <button
      type="button"
      onclick={scaleDown}
      disabled={settings.scale <= SCALE_MIN}
      aria-label="Reducir el tamaño del texto"
    >
      Reducir
    </button>
    <output aria-live="polite">{settings.scale} %</output>
    <button
      type="button"
      onclick={scaleUp}
      disabled={settings.scale >= SCALE_MAX}
      aria-label="Aumentar el tamaño del texto"
    >
      Aumentar
    </button>
    <span class="small">También con Alt + flecha arriba / abajo.</span>
  </div>

  <h2>Atajos de teclado</h2>
  <ul class="shortcuts">
    <li><kbd>Alt</kbd> + <kbd>↑</kbd> / <kbd>↓</kbd> — cambia el tamaño del texto.</li>
    <li><kbd>Tab</kbd> — recorre los controles en orden lógico.</li>
    <li><kbd>Escape</kbd> — cierra la capa superior abierta.</li>
  </ul>
  <p class="small">
    Se documentarán aquí el resto de atajos (paleta de comandos, guardado,
    modo foco y búsqueda) al cablearlos con sus secciones.
  </p>

  {#if editorOpen && editorBase}
    <ThemeEditor base={editorBase} onsave={saveTheme} onclose={() => (editorOpen = false)} />
  {/if}
</section>

<style>
  section {
    max-width: 860px;
  }

  .controls {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    flex-wrap: wrap;
    margin-bottom: var(--sp-3);
  }

  .controls button {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    padding: var(--sp-2) var(--sp-3);
    cursor: pointer;
    min-height: 40px;
    min-width: 32px;
  }

  .controls button[aria-pressed="true"] {
    background: var(--accent);
    color: var(--accent-ink);
    border-color: var(--accent);
    font-weight: 600;
  }

  .controls button:disabled {
    opacity: 0.55;
    cursor: not-allowed;
  }

  .controls output {
    font-weight: 600;
    min-width: 5.5ch;
    text-align: center;
  }

  .shortcuts {
    margin: 0 0 var(--sp-2);
    padding-left: var(--sp-3);
  }

  .shortcuts li {
    margin-bottom: var(--sp-1);
  }
</style>
