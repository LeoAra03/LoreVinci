<script lang="ts">
  // Biblioteca de obras: crear, abrir, renombrar, copias, exportar y eliminar.
  // La lógica vive en la capa de comandos (Anexo E); esta vista solo dibuja.
  // Sin modales: las confirmaciones ocurren en línea y los avisos son
  // temporales en una región aria-live (§17).

  import { onMount } from "svelte";

  import {
    ipc,
    isTauri,
    setIpcFallbacks,
    type Envelope,
    type ProjectSummary,
  } from "../lib/ipc";
  import { navigate } from "../lib/router.svelte";

  type Preset = { id: string; title: string };

  let projects = $state<ProjectSummary[]>([]);
  let presets = $state<Preset[]>([]);
  let searchQuery = $state("");
  let createOpen = $state(false);
  let kindFilter = $state<"all" | "fic" | "rol">("all");
  let filteredProjects = $derived(projects.filter((project) => {
    const query = searchQuery.trim().toLocaleLowerCase();
    return (kindFilter === "all" || project.kind === kindFilter)
      && (!query || `${project.title} ${project.seed} ${project.status}`.toLocaleLowerCase().includes(query));
  }));
  let notice = $state("");
  let loading = $state(true);
  let errorText = $state("");

  let title = $state("");
  let kind = $state<"rol" | "fic">("rol");
  let preset = $state("");
  let player = $state("Tú");
  let premise = $state("");
  let renaming = $state("");
  let renameText = $state("");
  let confirming = $state("");

  let noticeTimer: ReturnType<typeof setTimeout> | undefined;

  function say(message: string): void {
    notice = message;
    if (noticeTimer) clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => (notice = ""), 4000);
  }

  function fail(env: Envelope<unknown>): void {
    errorText = env.ok ? "" : env.message;
  }

  function formatDate(iso: string): string {
    const date = new Date(iso.replace(" ", "T") + "Z");
    return Number.isNaN(date.getTime())
      ? iso
      : date.toLocaleDateString(undefined, {
          year: "numeric",
          month: "short",
          day: "numeric",
        });
  }

  async function refresh(): Promise<void> {
    loading = true;
    const env = await ipc<{ projects: ProjectSummary[] }>("project.list");
    if (env.ok) {
      projects = env.data.projects;
      errorText = "";
    } else {
      fail(env);
    }
    loading = false;
  }

  async function create(): Promise<void> {
    const env = await ipc<{ project: ProjectSummary }>("project.create", {
      title: title.trim(),
      kind,
      preset: preset || null,
      player: player.trim() || "Tú",
      premise: premise.trim() || null,
    });
    if (!env.ok) {
      fail(env);
      return;
    }
    title = "";
    premise = "";
    createOpen = false;
    try { localStorage.setItem("lorevinci.activeProject", env.data.project.id); } catch { /* Abrir desde Biblioteca sigue disponible. */ }
    await refresh();
    say(`Obra creada: ${env.data.project.title}`);
    navigate(env.data.project.kind === "fic" ? "studio" : "mundo-rol");
  }

  async function abrir(project: ProjectSummary): Promise<void> {
    const env = await ipc("project.open", { id: project.id });
    if (!env.ok) {
      fail(env);
      return;
    }
    try { localStorage.setItem("lorevinci.activeProject", project.id); } catch { /* La apertura IPC ya cargó la obra en memoria. */ }
    say(`Abierta: ${project.title}`);
    navigate(project.kind === "fic" ? "studio" : "mundo-rol");
  }

  async function renombrar(project: ProjectSummary): Promise<void> {
    const env = await ipc("project.rename", {
      id: project.id,
      title: renameText.trim(),
    });
    renaming = "";
    if (!env.ok) {
      fail(env);
      return;
    }
    await refresh();
    say("Título actualizado");
  }

  async function copia(project: ProjectSummary): Promise<void> {
    const env = await ipc("project.snapshot", {
      id: project.id,
      reason: "manual",
    });
    if (!env.ok) {
      fail(env);
      return;
    }
    say(`Copia de seguridad de «${project.title}» guardada`);
  }

  async function exportar(project: ProjectSummary): Promise<void> {
    const env = await ipc<{ export: { filename: string } }>("project.export", {
      id: project.id,
    });
    if (!env.ok) {
      fail(env);
      return;
    }
    say(`Exportado: ${env.data.export.filename}`);
  }

  async function eliminar(project: ProjectSummary): Promise<void> {
    confirming = "";
    const env = await ipc("project.delete", { id: project.id });
    if (!env.ok) {
      fail(env);
      return;
    }
    await refresh();
    say(`Obra eliminada: ${project.title} (sigue en su carpeta)`);
  }

  function ruta(project: ProjectSummary): string {
    return project.kind === "fic" ? "Estudio" : "MundoRol";
  }

  onMount(() => {
    // En el navegador (sin escritorio) la biblioteca usa una fachada local
    // para que el panel se pueda ver y probar; en Tauri manda el store real.
    if (!isTauri()) {
      const KEY = "lorevinci.demo.biblioteca";
      let demo: ProjectSummary[] = [];
      try {
        demo = JSON.parse(localStorage.getItem(KEY) ?? "[]") as ProjectSummary[];
      } catch {
        demo = [];
      }
      const save = (list: ProjectSummary[]): void => {
        demo = list;
        localStorage.setItem(KEY, JSON.stringify(list));
      };
      setIpcFallbacks({
        "project.list": () => ({ projects: demo }),
        "project.create": (args) => {
          const now = new Date().toISOString();
          const project: ProjectSummary = {
            id: `demo-${Date.now()}`,
            title: String(args.title ?? "Obra"),
            slug: String(args.title ?? "obra").toLowerCase().replace(/\s+/g, "-"),
            kind: String(args.kind ?? "rol"),
            status: "draft",
            seed: String(args.preset ?? "libre"),
            pov: "segunda",
            tense: "presente",
            target_pages: 90,
            words_per_page: 250,
            canon_sealed: false,
            created_at: now,
            updated_at: now,
          };
          save([project, ...demo]);
          return { project };
        },
        "project.rename": (args) => {
          const list = demo.map((p) =>
            p.id === args.id ? { ...p, title: String(args.title) } : p,
          );
          save(list);
          return { project: list[0] };
        },
        "project.delete": (args) => {
          save(demo.filter((p) => p.id !== args.id));
          return {};
        },
        "project.snapshot": () => ({ snapshot: { id: "demo" } }),
        "project.export": () => ({
          export: { filename: "demo.lorevinci.json" },
        }),
      });
    }
    void refresh();
    void (async () => {
      const env = await ipc<{ presets: Preset[] }>("preset.list");
      if (env.ok) presets = env.data.presets;
    })();
    return () => {
      if (noticeTimer) clearTimeout(noticeTimer);
    };
  });
</script>

<header class="page-heading">
  <div><p class="eyebrow">Archivo privado · solo en este equipo</p><h1>Biblioteca</h1>
    <p class="lead">Tus mundos y manuscritos, organizados para volver a ellos cuando quieras.</p></div>
  <div class="heading-actions"><span class="local-badge"><span aria-hidden="true"></span>Sin conexión</span><button type="button" class="new-work" class:primary={!createOpen} aria-expanded={createOpen} aria-controls="create-work-panel" onclick={() => createOpen = !createOpen}>{createOpen ? "Cerrar formulario" : "Nueva obra"}</button></div>
</header>

<p class="notice" role="status" aria-live="polite">{notice}</p>
{#if errorText}
  <p class="error">{errorText}</p>
{/if}

{#if createOpen}
<section id="create-work-panel" class="create-section" aria-labelledby="crear-titulo">
  <h2 id="crear-titulo">Crear una obra</h2>
  <form
    class="create"
    onsubmit={(event) => {
      event.preventDefault();
      void create();
    }}
  >
    <label>
      <span>Título</span>
      <input
        bind:value={title}
        required
        placeholder="El Circo del Sur"
        autocomplete="off"
      />
    </label>
    <fieldset>
      <legend>Producto</legend>
      <label class="radio">
        <input type="radio" bind:group={kind} value="rol" />
        <span>MundoRol</span>
      </label>
      <label class="radio">
        <input type="radio" bind:group={kind} value="fic" />
        <span>Estudio</span>
      </label>
    </fieldset>
    <label>
      <span>Escenario</span>
      <select bind:value={preset}>
        <option value="">Un lugar que no debería existir</option>
        {#each presets as p (p.id)}
          <option value={p.id}>{p.title}</option>
        {/each}
      </select>
    </label>
    <label>
      <span>Tu nombre en la obra</span>
      <input bind:value={player} autocomplete="off" />
    </label>
    <label class="wide">
      <span>Premisa (opcional)</span>
      <input
        bind:value={premise}
        placeholder="Una carretera sin final conocido"
        autocomplete="off"
      />
    </label>
    <button type="submit" class="primary">Crear y abrir</button>
  </form>
</section>
{/if}

<section aria-labelledby="lista-titulo">
  <div class="collection-heading"><div><p class="eyebrow">Colección local</p><h2 id="lista-titulo">Tus obras</h2></div><span class="count" aria-live="polite">{filteredProjects.length} {filteredProjects.length === 1 ? "obra" : "obras"}</span></div>
  <div class="collection-tools">
    <label class="search"><span class="sr-only">Buscar en la biblioteca</span><svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.7"><circle cx="10.8" cy="10.8" r="6.8"/><path d="m16 16 4.5 4.5"/></svg><input type="search" bind:value={searchQuery} placeholder="Buscar por título, semilla o estado" /></label>
    <div class="filters" role="group" aria-label="Filtrar por tipo de obra">
      <button type="button" class:active={kindFilter === "all"} aria-pressed={kindFilter === "all"} onclick={() => kindFilter = "all"}>Todas</button>
      <button type="button" class:active={kindFilter === "rol"} aria-pressed={kindFilter === "rol"} onclick={() => kindFilter = "rol"}>MundoRol</button>
      <button type="button" class:active={kindFilter === "fic"} aria-pressed={kindFilter === "fic"} onclick={() => kindFilter = "fic"}>Estudio</button>
    </div>
  </div>
  {#if loading}
    <p class="lead">Cargando biblioteca…</p>
  {:else if projects.length === 0}
    <div class="empty-state"><h3>Tu biblioteca está esperando su primera historia</h3><p>Crea un mundo de rol o un manuscrito; ambos se guardan localmente.</p></div>
  {:else if filteredProjects.length === 0}
    <div class="empty-state"><h3>No encontramos coincidencias</h3><p>Prueba otro término o cambia el filtro de tipo.</p><button type="button" onclick={() => { searchQuery = ""; kindFilter = "all"; }}>Limpiar filtros</button></div>
  {:else}
    <ul class="cards">
      {#each filteredProjects as project (project.id)}
        <li class="card">
          <div class="head">
            <h3>{project.title}</h3>
            <span class="badge">{ruta(project)}</span>
            <span class="badge soft">{project.status}</span>
          </div>
          <p class="meta">
            Semilla {project.seed} · Creada {formatDate(project.created_at)} ·
            Guardada {formatDate(project.updated_at)}
          </p>
          {#if renaming === project.id}
            <form
              class="rename"
              onsubmit={(event) => {
                event.preventDefault();
                void renombrar(project);
              }}
            >
              <input bind:value={renameText} aria-label="Nuevo título" />
              <button type="submit">Guardar</button>
              <button type="button" onclick={() => (renaming = "")}>
                Cancelar
              </button>
            </form>
          {:else if confirming === project.id}
            <p class="confirm">
              ¿Eliminar «{project.title}»? La obra seguirá en su carpeta.
              <button type="button" class="danger" onclick={() => void eliminar(project)}>
                Sí, eliminar
              </button>
              <button type="button" onclick={() => (confirming = "")}>
                No
              </button>
            </p>
          {:else}
            <div class="actions">
              <button type="button" onclick={() => void abrir(project)}>
                Abrir
              </button>
              <button
                type="button"
                onclick={() => {
                  renaming = project.id;
                  renameText = project.title;
                }}
              >
                Renombrar
              </button>
              <button type="button" onclick={() => void copia(project)}>
                Copia de seguridad
              </button>
              <button type="button" onclick={() => void exportar(project)}>
                Exportar
              </button>
              <button
                type="button"
                class="danger"
                onclick={() => (confirming = project.id)}
              >
                Eliminar
              </button>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  header {
    margin-bottom: var(--sp-4);
  }

  h1 {
    font-family: var(--font-serif);
    font-size: calc(1.8rem * var(--text-scale));
    margin: 0 0 var(--sp-1);
  }

  h2 {
    font-family: var(--font-serif);
    font-size: calc(1.15rem * var(--text-scale));
    margin: var(--sp-4) 0 var(--sp-2);
  }

  .lead {
    color: var(--text-soft);
    margin: 0;
  }

  .notice {
    min-height: 1.5em;
    color: var(--ok);
    margin: var(--sp-2) 0 0;
  }

  .error {
    color: var(--bad);
    margin: var(--sp-1) 0 0;
  }

  .create {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: var(--sp-3);
    padding: var(--sp-3);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    background: var(--bg-soft);
    align-items: end;
  }

  .create label {
    display: flex;
    flex-direction: column;
    gap: var(--sp-1);
    font-size: calc(0.9rem * var(--text-scale));
    color: var(--text-soft);
  }

  .create .wide {
    grid-column: 1 / -1;
  }

  .create fieldset {
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    display: flex;
    gap: var(--sp-3);
    min-height: 44px;
    align-items: center;
  }

  .create .radio {
    flex-direction: row;
    align-items: center;
    gap: var(--sp-1);
    color: var(--text);
  }

  input,
  select {
    font: inherit;
    color: var(--text);
    background: var(--bg);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    padding: var(--sp-2);
    min-height: 36px;
    width: 100%;
    box-sizing: border-box;
  }

  button {
    font: inherit;
    min-height: 36px;
    padding: 0 var(--sp-3);
    border-radius: var(--radius-sm);
    border: 1px solid var(--line);
    background: var(--surface);
    color: var(--text);
    cursor: pointer;
    transition: background var(--motion-fast) var(--motion-ease);
  }

  button:hover {
    background: var(--bg-soft);
  }

  button.primary {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-ink);
    font-weight: 600;
  }

  button.danger {
    color: var(--bad);
    border-color: var(--bad);
    background: var(--bad-soft);
  }

  .cards {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: var(--sp-3);
    grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
  }

  .card {
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    padding: var(--sp-3);
    background: var(--bg-soft);
  }

  .head {
    display: flex;
    align-items: baseline;
    gap: var(--sp-2);
    flex-wrap: wrap;
  }

  .head h3 {
    font-family: var(--font-serif);
    font-size: calc(1.15rem * var(--text-scale));
    margin: 0;
  }

  .badge {
    font-size: calc(0.8rem * var(--text-scale));
    padding: 2px var(--sp-2);
    border-radius: 999px;
    background: var(--accent);
    color: var(--accent-ink);
  }

  .badge.soft {
    background: var(--surface);
    color: var(--text-soft);
  }

  .meta {
    color: var(--text-soft);
    font-size: calc(0.85rem * var(--text-scale));
    margin: var(--sp-2) 0;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sp-2);
  }

  .rename {
    display: flex;
    gap: var(--sp-2);
    flex-wrap: wrap;
    align-items: center;
  }

  .rename input {
    max-width: 260px;
  }

  .confirm {
    display: flex;
    gap: var(--sp-2);
    align-items: center;
    flex-wrap: wrap;
    color: var(--bad);
    margin: 0;
  }

  .page-heading { display: flex; justify-content: space-between; align-items: flex-start; gap: 1rem; margin-bottom: 1.75rem; }
  .page-heading h1 { margin-bottom: 0.3rem; font-size: clamp(2rem, 4vw, 2.8rem); }
  .eyebrow { margin: 0 0 0.3rem; color: var(--text-soft); font-size: 0.72rem; font-weight: 700; letter-spacing: 0.1em; text-transform: uppercase; }
  .local-badge { display: inline-flex; align-items: center; gap: 0.45rem; margin-top: 0.4rem; padding: 0.4rem 0.7rem; border: 1px solid var(--line); border-radius: var(--radius-full); color: var(--text-soft); font-size: 0.78rem; white-space: nowrap; }
  .local-badge span { width: 0.45rem; height: 0.45rem; border-radius: 50%; background: var(--ok); }
  .collection-heading { display: flex; justify-content: space-between; align-items: end; gap: 1rem; margin-top: 2rem; }
  .collection-heading h2 { margin: 0; font-size: 1.45rem; }
  .collection-heading .eyebrow { margin-bottom: 0.15rem; }
  .count { color: var(--text-soft); font-size: 0.82rem; font-variant-numeric: tabular-nums; }
  .collection-tools { display: flex; justify-content: space-between; align-items: center; gap: 0.8rem; margin: 1rem 0 1.1rem; }
  .search { position: relative; display: flex; align-items: center; flex: 1; max-width: 480px; }
  .search svg { position: absolute; left: 0.8rem; width: 18px; height: 18px; color: var(--text-soft); pointer-events: none; }
  .search input { min-height: 44px; padding-left: 2.55rem; border-radius: var(--radius-full); background: var(--surface); }
  .sr-only { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0,0,0,0); white-space: nowrap; border: 0; }
  .filters { display: flex; gap: 0.35rem; padding: 0.25rem; border: 1px solid var(--line); border-radius: var(--radius-full); background: var(--bg-soft); }
  .filters button { min-height: 36px; padding-inline: 0.8rem; border-color: transparent; border-radius: var(--radius-full); background: transparent; color: var(--text-soft); font-size: 0.82rem; white-space: nowrap; }
  .filters button.active { border-color: var(--accent); color: var(--text); background: var(--surface); }
  .cards { grid-template-columns: repeat(auto-fill, minmax(min(100%, 275px), 1fr)); gap: 0.8rem; }
  .card { display: flex; min-width: 0; flex-direction: column; min-height: 205px; padding: 1rem; border-radius: var(--radius-lg); background: color-mix(in srgb, var(--surface) 85%, var(--bg-soft)); transition: border-color var(--dur-fast) var(--ease), transform var(--dur-fast) var(--ease); }
  .card:hover { border-color: color-mix(in srgb, var(--accent) 50%, var(--line)); transform: translateY(-1px); }
  .head { align-items: center; }
  .head h3 { flex: 1 1 100%; min-width: 0; overflow-wrap: anywhere; }
  .badge { border: 1px solid var(--line); background: transparent; color: var(--text-soft); }
  .badge.soft { border-color: transparent; background: var(--bg-soft); }
  .meta { flex: 1; overflow-wrap: anywhere; }
  .actions { padding-top: 0.75rem; border-top: 1px solid color-mix(in srgb, var(--line) 72%, transparent); }
  .actions button { min-height: 40px; padding-inline: 0.65rem; font-size: 0.82rem; }
  .empty-state { padding: 1.25rem; border: 1px dashed var(--line); border-radius: var(--radius-md); color: var(--text-soft); }
  .empty-state h3 { color: var(--text); font-family: var(--font-serif); }
  .empty-state button { min-height: 40px; }

  @media (max-width: 760px) {
    .collection-tools { align-items: stretch; flex-direction: column; }
    .search { max-width: none; }
    .filters { align-self: flex-start; max-width: 100%; overflow-x: auto; }
  }
  @media (max-width: 480px) {
    .page-heading { flex-direction: column; }
    .collection-heading { align-items: baseline; }
    .cards { grid-template-columns: minmax(0, 1fr); }
  }
  @media (prefers-reduced-motion: reduce) {
    button, .card { transition: none; }
    .card:hover { transform: none; }
  }
</style>
