<script lang="ts">
  import { ipc, type Envelope, type ProjectSummary } from "../lib/ipc";
  import { navigate } from "../lib/router.svelte";

  let file = $state<File | null>(null);
  let busy = $state(false);
  let error = $state("");
  let imported = $state<ProjectSummary | null>(null);

  async function importFile(event: SubmitEvent) {
    event.preventDefault();
    if (!file || busy) return;
    if (file.size === 0 || file.size > 16 * 1024 * 1024) {
      error = "El archivo debe tener contenido y no superar 16 MiB.";
      return;
    }
    busy = true; error = "";
    try {
      const text = await file.text();
      const response: Envelope<{ project: ProjectSummary }> = await ipc("project.import", { text });
      if (!response.ok) error = response.message;
      else {
        imported = response.data.project;
        try { localStorage.setItem("lorevinci.activeProject", imported.id); } catch { /* La Biblioteca permite abrirla igualmente. */ }
      }
    } catch {
      error = "No se pudo leer el archivo. Conserva el original y vuelve a intentarlo.";
    }
    busy = false;
  }
</script>

<svelte:head><title>Importar obra · LoreVinci</title><meta name="description" content="Importa una copia de seguridad local de LoreVinci." /></svelte:head>

<section aria-labelledby="import-title">
  <p class="eyebrow">Transferencia local</p>
  <h1 id="import-title">Importar obra</h1>
  <p class="lead">Restaura una copia de seguridad JSON creada por LoreVinci. El archivo se lee localmente y no se transmite.</p>

  {#if error}<p class="notice error" role="alert">{error}</p>{/if}
  {#if imported}
    <div class="success" role="status" aria-live="polite"><h2>Obra restaurada</h2><p>{imported.title} está en esta biblioteca.</p><div><button type="button" class="primary" onclick={() => navigate("library")}>Ver Biblioteca</button><button type="button" onclick={() => navigate(imported?.kind === "fic" ? "studio" : "mundo-rol")}>Abrir obra</button></div></div>
  {:else}
    <form onsubmit={importFile}>
      <label for="backup-file">Copia de seguridad</label>
      <input id="backup-file" type="file" accept=".json,application/json" onchange={(event) => { file = event.currentTarget.files?.[0] ?? null; error = ""; }} />
      {#if file}<p class="file-info">{file.name} · {(file.size / 1024).toFixed(0)} KiB</p>{/if}
      <p class="help">Límite: 16 MiB. La importación verifica la estructura y la firma antes de añadir la obra. El archivo original no se modifica.</p>
      <button type="submit" class="primary" disabled={!file || busy}>{busy ? "Verificando…" : "Verificar e importar"}</button>
    </form>
  {/if}
</section>

<style>
  section { width: min(100%, 760px); }
  h1, h2 { font-family: var(--font-serif); }
  .eyebrow { color: var(--text-soft); font-size: 0.72rem; font-weight: 700; letter-spacing: 0.1em; text-transform: uppercase; }
  .lead { color: var(--text-soft); }
  form, .success { display: grid; gap: 0.75rem; margin-top: 1.5rem; padding: clamp(1rem, 4vw, 1.5rem); border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  label { font-weight: 700; }
  input[type="file"] { width: 100%; min-height: 44px; padding: 0.65rem; border: 1px solid var(--line); border-radius: var(--radius-sm); color: var(--text); background: var(--bg); }
  .help, .file-info { margin: 0; color: var(--text-soft); font-size: 0.9rem; overflow-wrap: anywhere; }
  button { min-height: 44px; padding: 0.6rem 0.9rem; border: 1px solid var(--line); border-radius: var(--radius-sm); color: var(--text); background: var(--bg); font: inherit; cursor: pointer; }
  button.primary { color: var(--accent-ink); border-color: var(--accent); background: var(--accent); font-weight: 700; }
  button:disabled { opacity: 0.6; cursor: not-allowed; }
  .success > div { display: flex; flex-wrap: wrap; gap: 0.5rem; }
  .notice { padding: 0.8rem; border: 1px solid var(--bad); border-radius: var(--radius-sm); }
</style>
