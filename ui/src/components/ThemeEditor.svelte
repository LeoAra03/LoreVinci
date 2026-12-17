<script lang="ts">
  import { untrack } from "svelte";

  import { trapFocus } from "../lib/a11y";
  import {
    CONTRAST_PAIRS,
    MIN_CONTRAST,
    TOKEN_KEYS,
    type ThemeContract,
    contrastRatio,
    exportThemeJson,
    parseCustomTheme,
    validateTheme,
  } from "../lib/theme";

  // Contrato (Anexo F): theme (base de edición), onsave, onclose.
  let {
    base,
    onsave,
    onclose,
  }: {
    base: ThemeContract;
    onsave: (theme: ThemeContract) => void;
    onclose: () => void;
  } = $props();

  // El borrador nace copiando la base al abrir el diálogo (valor inicial).
  let draft = $state<ThemeContract>(untrack(() => structuredClone(base)));
  let errors = $state<string[]>([]);
  let fileInput: HTMLInputElement;

  const pairs = $derived(
    CONTRAST_PAIRS.map(([a, b]) => ({
      a,
      b,
      ratio: contrastRatio(draft.tokens[a], draft.tokens[b]),
    })),
  );

  function save(): void {
    const found = validateTheme(draft);
    errors = found;
    if (found.length === 0) {
      onsave(draft);
    }
  }

  function exportDraft(): void {
    const blob = new Blob([exportThemeJson(draft)], { type: "application/json" });
    const url = URL.createObjectURL(blob);
    const a = document.createElement("a");
    a.href = url;
    a.download = `tema-${draft.id || "personalizado"}.json`;
    a.click();
    URL.revokeObjectURL(url);
  }

  async function importFile(event: Event): Promise<void> {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    const text = await file.text();
    const parsed = parseCustomTheme(text);
    if (parsed.ok) {
      const keepId = draft.id;
      draft = { ...parsed.theme, id: keepId };
      errors = [];
    } else {
      errors = parsed.errors;
    }
    input.value = "";
  }

  function onKeydown(event: KeyboardEvent): void {
    if (event.key === "Escape") {
      event.stopPropagation();
      onclose();
    }
  }
</script>

<div
  class="backdrop"
  role="presentation"
  onclick={(event) => {
    if (event.target === event.currentTarget) onclose();
  }}
>
  <div
    class="dialog"
    role="dialog"
    aria-modal="true"
    aria-labelledby="theme-editor-title"
    tabindex="-1"
    use:trapFocus
    onkeydown={onKeydown}
  >
    <h2 id="theme-editor-title">Tema personalizado</h2>
    <p class="small">
      Quince colores con contraste AA obligatorio. El tema se guarda en este
      equipo y se puede exportar como JSON.
    </p>

    <div class="fields">
      <label>
        <span>Nombre</span>
        <input type="text" bind:value={draft.name} maxlength="40" />
      </label>
      <fieldset>
        <legend>Modo</legend>
        <label class="inline">
          <input type="radio" name="mode" value="light" bind:group={draft.mode} />
          <span>Claro</span>
        </label>
        <label class="inline">
          <input type="radio" name="mode" value="dark" bind:group={draft.mode} />
          <span>Oscuro</span>
        </label>
      </fieldset>
    </div>

    <ul class="tokens" role="list">
      {#each TOKEN_KEYS as key (key)}
        <li>
          <label class="token">
            <span class="key">{key}</span>
            <input type="color" bind:value={draft.tokens[key]} aria-label="Color de {key}" />
            <input
              type="text"
              spellcheck="false"
              maxlength="7"
              bind:value={draft.tokens[key]}
              aria-label="Hexadecial de {key}"
            />
          </label>
        </li>
      {/each}
    </ul>

    <h3>Contraste</h3>
    <ul class="pairs" role="list">
      {#each pairs as pair (pair.a)}
        <li class:fail={pair.ratio < MIN_CONTRAST}>
          <span>{pair.a} / {pair.b}</span>
          <span>
            {pair.ratio.toFixed(2)} · {pair.ratio >= MIN_CONTRAST ? "AA" : "insuficiente"}
          </span>
        </li>
      {/each}
    </ul>

    {#if errors.length > 0}
      <div class="errors" role="alert" aria-live="polite">
        <strong>No se puede guardar todavía:</strong>
        <ul>
          {#each errors as error (error)}
            <li>{error}</li>
          {/each}
        </ul>
      </div>
    {/if}

    <div class="footer">
      <button type="button" class="primary" onclick={save}>Guardar y aplicar</button>
      <button type="button" onclick={onclose}>Cancelar</button>
      <button type="button" onclick={exportDraft}>Exportar JSON</button>
      <button type="button" onclick={() => fileInput.click()}>Importar JSON</button>
      <input
        type="file"
        accept="application/json,.json"
        hidden
        bind:this={fileInput}
        onchange={importFile}
      />
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    background: rgb(0 0 0 / 0.5);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: var(--sp-3);
    z-index: 20;
  }

  .dialog {
    background: var(--surface);
    color: var(--text);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-2);
    padding: var(--sp-4);
    max-width: 720px;
    max-height: 90vh;
    overflow: auto;
  }

  .fields {
    display: flex;
    gap: var(--sp-3);
    align-items: flex-end;
    margin-bottom: var(--sp-3);
    flex-wrap: wrap;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: var(--sp-1);
    font-size: calc(0.9rem * var(--text-scale));
  }

  label.inline {
    flex-direction: row;
    align-items: center;
    gap: var(--sp-1);
    margin-right: var(--sp-2);
  }

  fieldset {
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
  }

  input[type="text"] {
    background: var(--bg-soft);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    padding: var(--sp-1);
    min-height: 32px;
  }

  input[type="color"] {
    width: 44px;
    height: 32px;
    padding: 2px;
    background: var(--bg-soft);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .tokens {
    list-style: none;
    margin: 0 0 var(--sp-3);
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: var(--sp-1) var(--sp-2);
  }

  .token {
    flex-direction: row;
    align-items: center;
    gap: var(--sp-1);
  }

  .token .key {
    flex: 1;
    font-family: ui-monospace, Menlo, Consolas, monospace;
    font-size: calc(0.82rem * var(--text-scale));
  }

  .token input[type="text"] {
    width: 84px;
  }

  .pairs {
    list-style: none;
    margin: 0 0 var(--sp-3);
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
    gap: var(--sp-1);
  }

  .pairs li {
    display: flex;
    justify-content: space-between;
    gap: var(--sp-2);
    padding: var(--sp-1) var(--sp-2);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    font-size: calc(0.85rem * var(--text-scale));
  }

  .pairs li.fail {
    border-color: var(--bad);
  }

  .errors {
    border: 1px solid var(--bad);
    border-radius: var(--radius-md);
    padding: var(--sp-2);
    margin-bottom: var(--sp-3);
    color: var(--text);
  }

  .errors ul {
    margin: var(--sp-1) 0 0;
    padding-left: var(--sp-3);
  }

  .footer {
    display: flex;
    gap: var(--sp-2);
    flex-wrap: wrap;
  }

  .footer button {
    border: 1px solid var(--line);
    background: var(--bg-soft);
    border-radius: var(--radius-md);
    padding: var(--sp-2) var(--sp-3);
    cursor: pointer;
    min-height: 40px;
  }

  .footer .primary {
    background: var(--accent);
    color: var(--accent-ink);
    border-color: var(--accent);
  }
</style>
