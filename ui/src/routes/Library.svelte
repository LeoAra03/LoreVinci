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
    localStorage.setItem("lorevinci.activeProject", env.data.project.id);
    await refresh();
    say(`Obra creada: ${env.data.project.title}`);
    navigate(kind === "fic" ? "studio" : "mundo-rol");
  }

  async function abrir(project: ProjectSummary): Promise<void> {
    const env = await ipc("project.open", { id: project.id });
    if (!env.ok) {
      fail(env);
      return;
    }
    localStorage.setItem("lorevinci.activeProject", project.id);
    say(`Obierta: ${project.title}`);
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

<header>
  <h1>Biblioteca</h1>
  <p class="lead">
    Tus obras guardadas en este equipo. Nada sale de aquí salvo lo que exportes.
  </p>
</header>

<p class="notice" role="status" aria-live="polite">{notice}</p>
{#if errorText}
  <p class="error">{errorText}</p>
{/if}

<section aria-labelledby="crear-titulo">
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

<section aria-labelledby="lista-titulo">
  <h2 id="lista-titulo">Tus obras</h2>
  {#if loading}
    <p class="lead">Cargando biblioteca…</p>
  {:else if projects.length === 0}
    <p class="lead">Todavía no hay obras. Crea la primera arriba.</p>
  {:else}
    <ul class="cards">
      {#each projects as project (project.id)}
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
              <button type="button" class="primary" onclick={() => void abrir(project)}>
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

  @media (prefers-reduced-motion: reduce) {
    button {
      transition: none;
    }
  }
</style>
