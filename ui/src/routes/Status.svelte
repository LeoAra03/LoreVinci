<script lang="ts">
  import { onMount } from "svelte";
  import { ipc, isTauri, type Envelope, type ProjectSummary } from "../lib/ipc";

  type CheckState = "checking" | "ready" | "limited" | "failed";
  interface Diagnostic { id: string; title: string; detail: string; state: CheckState }
  interface DraftIndex { drafts: unknown[]; warning?: string | null }

  let checks = $state<Diagnostic[]>([
    { id: "desktop", title: "Aplicación de escritorio", detail: "Comprobando el puente local…", state: "checking" },
    { id: "database", title: "Biblioteca local", detail: "Comprobando SQLite…", state: "checking" },
    { id: "drafts", title: "Borradores de mundo", detail: "Comprobando persistencia…", state: "checking" },
  ]);
  let busy = $state(false);
  let checkedAt = $state("");

  async function diagnose() {
    if (busy) return;
    busy = true;
    checks = checks.map((check) => ({ ...check, state: "checking", detail: "Comprobando…" }));

    const desktop = isTauri();
    checks[0] = {
      ...checks[0], state: desktop ? "ready" : "limited",
      detail: desktop ? "El puente IPC está conectado a la aplicación local." : "Abre esta vista desde LoreVinci Desktop para comprobar la base de datos.",
    };

    const projects: Envelope<{ projects: ProjectSummary[] }> = await ipc("project.list");
    checks[1] = projects.ok
      ? { ...checks[1], state: "ready", detail: `${projects.data.projects.length} obras disponibles en el almacén local.` }
      : { ...checks[1], state: "failed", detail: projects.message };

    const drafts: Envelope<DraftIndex> = await ipc("world.draft.list");
    checks[2] = drafts.ok
      ? { ...checks[2], state: drafts.data.warning ? "limited" : "ready", detail: drafts.data.warning ?? `${drafts.data.drafts.length} borradores recuperables desde SQLite.` }
      : { ...checks[2], state: "failed", detail: drafts.message };

    checkedAt = new Intl.DateTimeFormat("es-CL", { dateStyle: "medium", timeStyle: "short" }).format(new Date());
    busy = false;
  }

  onMount(() => { void diagnose(); });
</script>

<svelte:head><title>Estado local · LoreVinci</title><meta name="description" content="Diagnóstico local y privado de LoreVinci." /></svelte:head>

<section aria-labelledby="status-title">
  <p class="eyebrow">Diagnóstico privado</p>
  <h1 id="status-title">Estado local</h1>
  <p class="intro">Comprueba el almacenamiento y los borradores sin enviar datos fuera de este dispositivo. Esta revisión no realiza solicitudes de red.</p>

  <div class="summary" role="status" aria-live="polite">
    <span class="indicator" class:busy aria-hidden="true"></span>
    <div><strong>{busy ? "Revisión en curso" : "Ejecución local"}</strong><p>El motor, la caché visual y las exportaciones funcionan en el dispositivo. No hay conexión a LLM.</p></div>
    <button type="button" class="primary" onclick={diagnose} disabled={busy}>{busy ? "Comprobando…" : "Volver a comprobar"}</button>
  </div>

  <ul class="checks" aria-label="Comprobaciones locales">
    {#each checks as check (check.id)}
      <li class:ready={check.state === "ready"} class:limited={check.state === "limited"} class:failed={check.state === "failed"}>
        <span class="status-mark" aria-hidden="true"></span>
        <div><h2>{check.title}</h2><p>{check.detail}</p></div>
        <span class="state-label">{check.state === "checking" ? "En curso" : check.state === "ready" ? "Disponible" : check.state === "limited" ? "Limitado" : "No disponible"}</span>
      </li>
    {/each}
  </ul>
  {#if checkedAt}<p class="timestamp">Última revisión: {checkedAt}</p>{/if}
  <aside><h2>Privacidad y recuperación</h2><p>Los errores de almacenamiento se muestran aquí; los archivos existentes no se borran durante el diagnóstico. Si algo no está disponible, vuelve a comprobar tras resolver el problema local.</p></aside>
</section>

<style>
  section { width: min(100%, 900px); }
  .eyebrow { color: var(--text-soft); text-transform: uppercase; letter-spacing: 0.08em; font-size: 0.72rem; font-weight: 700; }
  h1, h2, p { overflow-wrap: anywhere; }
  h1 { margin-bottom: 0.35rem; font-family: var(--font-serif); }
  h2 { margin: 0; font-size: 1rem; }
  .intro { max-width: 68ch; color: var(--text-soft); }
  .summary { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: 1rem; margin: 1.5rem 0; padding: 1rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  .summary p, .checks p, aside p { margin: 0.25rem 0 0; color: var(--text-soft); }
  .indicator, .status-mark { width: 0.75rem; height: 0.75rem; border-radius: 50%; background: var(--ok); box-shadow: 0 0 0 4px color-mix(in srgb, var(--ok) 18%, transparent); }
  .indicator.busy { background: var(--warn); box-shadow: 0 0 0 4px color-mix(in srgb, var(--warn) 18%, transparent); }
  button { min-height: 42px; padding: 0.6rem 0.85rem; border: 1px solid var(--line); border-radius: var(--radius-sm); color: var(--text); background: var(--surface); font: inherit; font-weight: 600; cursor: pointer; }
  button.primary { border-color: var(--accent); color: var(--accent-ink); background: var(--accent); font-weight: 700; }
  button.primary:hover:not(:disabled) { border-color: var(--focus); background: var(--focus); }
  button:disabled { opacity: 0.65; cursor: wait; }
  .checks { display: grid; gap: 0.6rem; margin: 0; padding: 0; list-style: none; }
  .checks li { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; align-items: center; gap: 0.9rem; padding: 1rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--bg-soft); }
  .checks li.limited .status-mark { background: var(--warn); }
  .checks li.failed .status-mark { background: var(--bad); }
  .state-label { color: var(--text-soft); font-size: 0.85rem; white-space: nowrap; }
  .timestamp { margin: 0.75rem 0 1.5rem; color: var(--text-soft); font-size: 0.85rem; }
  aside { margin-top: 1.5rem; padding: 1rem; border-left: 2px solid var(--line); background: var(--surface); }
  @media (max-width: 620px) {
    .summary { grid-template-columns: auto minmax(0, 1fr); }
    .summary button { grid-column: 1 / -1; width: 100%; }
    .checks li { grid-template-columns: auto minmax(0, 1fr); }
    .state-label { grid-column: 2; }
  }
</style>
