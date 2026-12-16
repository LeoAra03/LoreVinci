<script lang="ts">
  import type { BuiltinTheme, ThemeContract } from "../lib/theme";

  // Contrato (Anexo F) como props de retorno: themes, onapply, onedit.
  let {
    themes,
    custom,
    activeId,
    onapply,
    onedit,
    onremove,
  }: {
    themes: BuiltinTheme[];
    custom: ThemeContract[];
    activeId: string;
    onapply: (id: string) => void;
    onedit: (theme: ThemeContract | null) => void;
    onremove: (id: string) => void;
  } = $props();
</script>

<div class="picker">
  <ul class="grid" role="list">
    {#each themes as theme (theme.id)}
      <li>
        <button
          type="button"
          class="chip"
          class:active={activeId === theme.id}
          aria-pressed={activeId === theme.id}
          onclick={() => onapply(theme.id)}
        >
          <span class="swatches" aria-hidden="true">
            <span class="swatch" style="background: {theme.modes.dark.bg}"></span>
            <span class="swatch" style="background: {theme.modes.dark.accent}"></span>
            <span class="swatch" style="background: {theme.modes.light.bg}"></span>
            <span class="swatch" style="background: {theme.modes.light.accent}"></span>
          </span>
          <span class="names">
            <span class="name">{theme.name}</span>
            <span class="meta">claro y oscuro</span>
          </span>
        </button>
      </li>
    {/each}
    {#each custom as theme (theme.id)}
      <li>
        <div class="chip custom" class:active={activeId === `custom:${theme.id}`}>
          <button
            type="button"
            class="chip-main"
            aria-pressed={activeId === `custom:${theme.id}`}
            onclick={() => onapply(`custom:${theme.id}`)}
          >
            <span class="swatches" aria-hidden="true">
              <span class="swatch" style="background: {theme.tokens.bg}"></span>
              <span class="swatch" style="background: {theme.tokens.accent}"></span>
            </span>
            <span class="names">
              <span class="name">{theme.name}</span>
              <span class="meta">personalizado · {theme.mode === "dark" ? "oscuro" : "claro"}</span>
            </span>
          </button>
          <span class="actions">
            <button type="button" class="link" onclick={() => onedit(theme)}>Editar</button>
            <button type="button" class="link" onclick={() => onremove(theme.id)}>Quitar</button>
          </span>
        </div>
      </li>
    {/each}
  </ul>
  <button type="button" class="primary" onclick={() => onedit(null)}>
    Nuevo tema personalizado
  </button>
</div>

<style>
  .grid {
    list-style: none;
    margin: 0 0 var(--sp-3);
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
    gap: var(--sp-2);
  }

  .chip {
    width: 100%;
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding: var(--sp-2);
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    cursor: pointer;
    text-align: left;
    min-height: 56px;
  }

  .chip.active {
    border-color: var(--accent);
    box-shadow: var(--shadow-1);
  }

  .chip-main {
    flex: 1;
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    background: none;
    border: 0;
    cursor: pointer;
    padding: 0;
    text-align: left;
    min-height: 32px;
  }

  .custom {
    flex-wrap: wrap;
  }

  .actions {
    display: flex;
    gap: var(--sp-1);
  }

  .swatches {
    display: flex;
    gap: 2px;
  }

  .swatch {
    width: 16px;
    height: 16px;
    border-radius: var(--radius-full);
    border: 1px solid var(--line);
    display: inline-block;
  }

  .names {
    display: flex;
    flex-direction: column;
  }

  .name {
    font-weight: 600;
  }

  .meta {
    font-size: calc(0.8rem * var(--text-scale));
    color: var(--text-soft);
  }

  .link {
    background: none;
    border: 0;
    color: var(--accent);
    cursor: pointer;
    padding: var(--sp-1);
    min-height: 32px;
    text-decoration: underline;
  }

  .primary {
    background: var(--accent);
    color: var(--accent-ink);
    border: 0;
    border-radius: var(--radius-md);
    padding: var(--sp-2) var(--sp-3);
    cursor: pointer;
    min-height: 40px;
  }
</style>
