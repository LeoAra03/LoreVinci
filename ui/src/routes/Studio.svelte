<script lang="ts">
  import { onMount } from "svelte";
  import { ipc, type Envelope } from "../lib/ipc";
  import { navigate } from "../lib/router.svelte";
  import { sceneBackground } from "../lib/backgrounds";
  import { loadSceneAsset } from "../lib/sceneAsset";
  import { portraitFor } from "../lib/portraits";
  import { pauseSpeaking, resumeSpeaking, speak, stopSpeaking } from "../lib/tts";
  import { readMixerSettings, saveMixerSettings } from "../lib/audio/mixer";

  interface Chapter { id: string; title: string; goal: string; paragraphs: string[]; status: string; target: number }
  interface Run { id: string; title: string; chapters: Chapter[]; outline: { text: string; done: boolean }[]; world?: { cast?: { name: string; alive: boolean }[] } }
  let run = $state<Run | null>(null);
  let selected = $state("");
  let chapterTitle = $state("");
  let goal = $state("");
  let manuscript = $state("");
  let message = $state("");
  let error = $state("");
  const savedMix = readMixerSettings();
  let speechRate = $state(savedMix.rate);
  let speechPitch = $state(savedMix.pitch);
  let speechVolume = $state(savedMix.volume);
  let busy = $state(false);
  let loading = $state(true);
  let autosaveTimer: ReturnType<typeof setTimeout> | undefined;
  let saveQueue: Promise<void> = Promise.resolve();
  let undoText = $state<string | null>(null);
  let manuscriptEditor = $state<HTMLTextAreaElement | undefined>(undefined);
  let projectId = $state("");
  let chapter = $derived(run?.chapters.find((item) => item.id === selected) ?? null);
  let words = $derived(manuscript.trim() ? manuscript.trim().split(/\s+/u).length : 0);
  let backgroundUrl = $state("");

  function readAloud() {
    const mix = saveMixerSettings({ rate: speechRate, pitch: speechPitch, volume: speechVolume });
    const result = speak(manuscript, "es-CL", mix);
    message = result === "started" ? "Lectura iniciada con la voz del sistema." : result === "empty" ? "No hay texto para leer." : "Este equipo no dispone de síntesis de voz del sistema.";
  }

  async function hydrateScene(id: string) {
    const seed = `${projectId}:${id}`;
    backgroundUrl = sceneBackground(seed);
    const image = await loadSceneAsset(seed, {
      get: async (key) => {
        const response = await ipc<{ mime: string; base64: string }>("visual.asset.get", { key });
        return response.ok ? response.data : null;
      },
      put: async (key, mime, content) => {
        const response = await ipc("visual.asset.put", { key, mime, content });
        if (!response.ok) throw new Error(response.message);
      },
    });
    if (selected === id) backgroundUrl = image;
  }

  function loadChapter(id: string) {
    selected = id;
    void hydrateScene(id);
    const item = run?.chapters.find((entry) => entry.id === id);
    if (!item) return;
    chapterTitle = item.title;
    goal = item.goal;
    manuscript = item.paragraphs.join("\n\n");
  }

  function queueCurrentSave(): Promise<boolean> {
    if (!run || !chapter) return Promise.resolve(true);
    const snapshot = {
      projectId, chapterId: chapter.id, title: chapterTitle, goal,
      paragraphs: manuscript.split(/\n\s*\n/u).map((part) => part.trim()).filter(Boolean),
    };
    let saved = false;
    const task = saveQueue.then(async () => {
      try {
        const response: Envelope<{ run: Run }> = await ipc("studio.chapter.save", snapshot);
        if (response.ok) { run = response.data.run; saved = true; }
        else error = response.message;
      } catch {
        error = "No se pudo guardar; conserva esta vista e inténtalo de nuevo.";
      }
    });
    saveQueue = task;
    return task.then(() => saved);
  }

  async function flushAutosave(): Promise<boolean> {
    if (autosaveTimer) { clearTimeout(autosaveTimer); autosaveTimer = undefined; }
    await saveQueue;
    return queueCurrentSave();
  }

  function scheduleAutosave() {
    if (autosaveTimer) clearTimeout(autosaveTimer);
    autosaveTimer = setTimeout(() => { autosaveTimer = undefined; void queueCurrentSave(); }, 700);
  }

  async function selectChapter(id: string) {
    if (busy || id === selected) return;
    if (!(await flushAutosave())) return;
    undoText = null;
    loadChapter(id);
  }

  async function syncRun(next: Run) {
    run = next;
    const active = next.chapters.find((item) => item.id === selected) ?? next.chapters[0];
    if (active) loadChapter(active.id);
  }

  async function load() {
    loading = true;
    error = "";
    try {
      projectId = localStorage.getItem("lorevinci.activeProject") ?? "";
    } catch {
      projectId = "";
      error = "El almacenamiento del navegador no está disponible. Abre la obra desde la Biblioteca.";
      loading = false;
      return;
    }
    if (!projectId) {
      error = "Abre una obra de tipo Estudio desde la Biblioteca para comenzar.";
      loading = false;
      return;
    }
    const response: Envelope<{ run: Run }> = await ipc("studio.get", { projectId });
    if (response.ok) { run = response.data.run; loadChapter(run.chapters[0]?.id ?? ""); }
    else error = response.message;
    loading = false;
  }

  async function save() {
    if (!run || !chapter || busy) return;
    busy = true; error = ""; message = "";
    if (await flushAutosave()) message = "Capítulo guardado localmente.";
    busy = false;
  }

  async function generate() {
    if (!run || !chapter || busy) return;
    busy = true; error = "";
    if (!(await flushAutosave())) { busy = false; return; }
    const paragraphs = manuscript.split(/\n\s*\n/u).map((part) => part.trim()).filter(Boolean);
    const response: Envelope<{ run: Run; text: string }> = await ipc("studio.chapter.draft", { projectId, chapterId: chapter.id, title: chapterTitle, goal, paragraphs });
    if (response.ok) { undoText = manuscript; syncRun(response.data.run); message = "Borrador generado sin conexión. Puedes deshacerlo."; }
    else error = response.message;
    busy = false;
  }

  async function revise(operation: string) {
    if (!run || !chapter || busy) return;
    busy = true; error = "";
    if (!(await flushAutosave())) { busy = false; return; }
    const paragraphs = manuscript.split(/\n\s*\n/u).map((part) => part.trim()).filter(Boolean);
    const start = manuscriptEditor?.selectionStart ?? 0;
    const end = manuscriptEditor?.selectionEnd ?? 0;
    let response: Envelope<{ run: Run; text: string }>;
    if (end > start) {
      const selected = manuscript.slice(start, end);
      const occurrence = manuscript.slice(0, start).split(selected).length - 1;
      response = await ipc("studio.chapter.reviseSelection", {
        projectId, chapterId: chapter.id, operation, title: chapterTitle, goal,
        paragraphs, selected, occurrence,
      });
    } else {
      response = await ipc("studio.chapter.revise", {
        projectId, chapterId: chapter.id, operation, title: chapterTitle, goal, paragraphs,
      });
    }
    if (response.ok) {
      undoText = manuscript;
      syncRun(response.data.run);
      message = end > start
        ? "Selección revisada y guardada. Puedes deshacerla."
        : "Capítulo revisado y guardado localmente. Puedes deshacerlo.";
    } else error = response.message;
    busy = false;
  }

  async function undo() {
    if (undoText === null) return;
    manuscript = undoText;
    undoText = null;
    await save();
    if (!error) message = "Texto anterior restaurado y guardado.";
  }

  async function exportManuscript(format: "md" | "html" | "epub" | "docx" | "pdf") {
    if (!projectId || busy) return;
    busy = true; error = "";
    if (!(await flushAutosave())) { busy = false; return; }
    const response: Envelope<{ filename: string; mime: string; base64: string }> = await ipc("studio.export", { projectId, format });
    if (response.ok) {
      try {
        const raw = atob(response.data.base64);
        const bytes = Uint8Array.from(raw, (char) => char.charCodeAt(0));
        const url = URL.createObjectURL(new Blob([bytes], { type: response.data.mime }));
        const link = document.createElement("a");
        link.href = url; link.download = response.data.filename;
        document.body.append(link); link.click(); link.remove();
        window.setTimeout(() => URL.revokeObjectURL(url), 1000);
        message = `Exportado: ${response.data.filename}`;
      } catch {
        error = "No se pudo preparar la descarga; tus capítulos siguen guardados localmente.";
      }
    } else error = response.message;
    busy = false;
  }

  onMount(() => {
    void load();
    return () => {
      if (autosaveTimer) { clearTimeout(autosaveTimer); autosaveTimer = undefined; }
      void flushAutosave();
      stopSpeaking();
    };
  });
</script>

<svelte:head><title>Estudio · LoreVinci</title></svelte:head>

<section aria-labelledby="ruta-title">
  <p class="eyebrow">Edición local · sin LLM</p>
  <h1 id="ruta-title">Estudio</h1>
  <p class="prose">Esquema, capítulos y revisiones reversibles. Las sugerencias procedurales funcionan sin red; el guardado permanece en esta instalación.</p>
  {#if error}<p class="notice error" role="alert">{error}</p>{/if}
  {#if message}<p class="notice" role="status" aria-live="polite">{message}</p>{/if}
  {#if loading}<p role="status" aria-live="polite">Abriendo la obra local…</p>{/if}
  {#if run}
    <h2>{run.title}</h2>
    <figure class="scene-card"><img src={backgroundUrl} alt="" aria-hidden="true" /><figcaption>Atmósfera local determinista · {selected}</figcaption></figure>
    {#if run.world?.cast?.length}
      <section class="portraits" aria-label="Personajes de la obra">
        {#each run.world.cast.filter((person) => person.alive).slice(0, 8) as person (person.name)}
          <figure><img src={portraitFor(person.name, `${projectId}:${person.name}`)} alt="" /><figcaption>{person.name}</figcaption></figure>
        {/each}
      </section>
    {/if}
    <div class="workspace">
      <aside class="chapter-rail" aria-label="Esquema y capítulos">
        <h3>Esquema</h3>
        <ol class="outline">{#each run.outline as beat}<li class:done={beat.done}>{beat.text}</li>{/each}</ol>
        <h3>Capítulos</h3>
        <nav>{#each run.chapters as item (item.id)}<button class:active={selected === item.id} type="button" onclick={() => { void selectChapter(item.id); }}>{item.title}<small>{item.status} · {item.paragraphs.join(" ").trim().split(/\s+/u).filter(Boolean).length} palabras</small></button>{/each}</nav>
      </aside>
      <article class="manuscript-sheet">
        {#if chapter}
          <div class="sheet-heading"><div><span class="eyebrow">{chapter.status}</span><label for="chapter-title">Título del capítulo</label><input id="chapter-title" bind:value={chapterTitle} oninput={scheduleAutosave} maxlength="160" /></div><span class="word-count">{words}<small>palabras · meta {chapter.target}</small></span></div>
          <label for="chapter-goal">Intención de la escena</label><textarea id="chapter-goal" class="goal-input" bind:value={goal} oninput={scheduleAutosave} rows="2" maxlength="1000"></textarea>
          <div class="editor-heading"><label for="manuscript">Manuscrito</label><span>Separación de párrafos conservada</span></div>
          <textarea id="manuscript" class="manuscript" bind:this={manuscriptEditor} bind:value={manuscript} oninput={scheduleAutosave} spellcheck="true" placeholder="Escribe aquí. Separa los párrafos con una línea en blanco." aria-describedby="editor-help"></textarea>
          <p id="editor-help" class="help">Tus palabras se guardan en este equipo. Las acciones de revisión se pueden deshacer.</p>
        {:else}<div class="empty-sheet"><h3>Esta obra todavía no tiene capítulos</h3><p>Los capítulos del esquema aparecerán aquí al abrir una obra compatible.</p></div>{/if}
      </article>
      {#if chapter}
        <aside class="tools-panel" aria-label="Herramientas editoriales">
          <div class="tool-heading"><span class="eyebrow">Edición</span><h3>Herramientas</h3></div>
          <button type="button" class="save-button" onclick={save} disabled={busy}>{busy ? "Guardando…" : "Guardar capítulo"}</button>
          <button type="button" onclick={generate} disabled={busy}>Continuar con borrador local</button>
          <section class="revision-tools" aria-labelledby="revision-title"><h4 id="revision-title">Revisión reversible</h4><p>Actúa sobre la selección o el capítulo completo.</p>
            <div class="revision-grid">
              <button type="button" class="primary" onclick={() => revise("polish")} disabled={busy || !manuscript.trim()}>Pulir</button>
              <button type="button" onclick={() => revise("tighten")} disabled={busy || !manuscript.trim()}>Reducir</button>
              <button type="button" onclick={() => revise("expand")} disabled={busy || !manuscript.trim()}>Expandir</button>
              <button type="button" onclick={() => revise("reframe")} disabled={busy || !manuscript.trim()}>Reescribir</button>
            </div>
            <button type="button" class="wide-button" onclick={undo} disabled={undoText === null}>Deshacer sugerencia</button>
          </section>
          <section class="export-tools" aria-labelledby="export-title"><h4 id="export-title">Exportar manuscrito</h4><div class="export-grid">
            <button type="button" onclick={() => exportManuscript("md")} disabled={busy}>Markdown</button>
            <button type="button" onclick={() => exportManuscript("epub")} disabled={busy}>EPUB</button>
            <button type="button" onclick={() => exportManuscript("docx")} disabled={busy}>DOCX</button>
            <button type="button" onclick={() => exportManuscript("pdf")} disabled={busy}>PDF</button>
            <button type="button" onclick={() => exportManuscript("html")} disabled={busy}>HTML</button>
          </div></section>
          <section class="voice-tools" aria-labelledby="voice-title"><h4 id="voice-title">Lectura del sistema</h4><div class="voice-actions">
            <button type="button" onclick={readAloud} disabled={!manuscript.trim()}>Leer en voz alta</button>
            <button type="button" onclick={() => { pauseSpeaking(); message = "Lectura pausada."; }}>Pausar</button>
            <button type="button" onclick={() => { resumeSpeaking(); message = "Lectura reanudada."; }}>Reanudar</button>
            <button type="button" onclick={() => { stopSpeaking(); message = "Lectura detenida."; }}>Detener</button>
          </div>
            <fieldset class="voice-mixer"><legend>Mezclador opcional</legend>
              <label>Velocidad <input type="range" min="0.5" max="2" step="0.1" bind:value={speechRate} /></label>
              <label>Tono <input type="range" min="0" max="2" step="0.1" bind:value={speechPitch} /></label>
              <label>Volumen <input type="range" min="0" max="1" step="0.1" bind:value={speechVolume} /></label>
            </fieldset>
          </section>
        </aside>
      {/if}
    </div>
    <button type="button" class="back" onclick={() => navigate("library")}>Volver a la Biblioteca</button>
  {/if}
</section>

<style>
  section { max-width: 1600px; }
  h1, h2, h3, h4 { font-family: var(--font-serif); }
  .eyebrow { display: block; margin: 0 0 .3rem; color: var(--text-soft); text-transform: uppercase; letter-spacing: .1em; font-size: .7rem; font-weight: 700; }
  .scene-card { height: 64px; position: relative; overflow: hidden; margin: .6rem 0 .9rem; border-radius: var(--radius-sm); border: 1px solid var(--line); background: var(--bg-soft); }
  .scene-card img { width: 100%; height: 100%; object-fit: cover; display: block; filter: saturate(.65); }
  .scene-card figcaption { position: absolute; left: .75rem; bottom: .4rem; color: white; text-shadow: 0 1px 4px #000; font-size: .75rem; }
  .portraits { display: flex; gap: .75rem; overflow-x: auto; margin-bottom: .8rem; }
  .portraits figure { display: grid; justify-items: center; gap: .25rem; margin: 0; font-size: .75rem; }
  .portraits img { width: 42px; height: 42px; border-radius: 50%; border: 1px solid var(--line); }
  .workspace { display: grid; grid-template-columns: minmax(190px, 235px) minmax(0, 1fr) minmax(220px, 270px); align-items: stretch; gap: .7rem; margin-top: 1rem; }
  .workspace aside, .manuscript-sheet { min-width: 0; padding: 1rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  .chapter-rail { max-height: min(74vh, 850px); overflow-y: auto; }
  .chapter-rail h3 { margin: .1rem 0 .65rem; font-size: 1rem; }
  .chapter-rail nav { display: grid; gap: .35rem; }
  .chapter-rail nav button { display: grid; gap: .2rem; width: 100%; text-align: left; padding: .55rem .6rem; color: var(--text); background: transparent; border: 1px solid transparent; border-radius: var(--radius-sm); font: inherit; cursor: pointer; }
  .chapter-rail nav button:hover { background: color-mix(in srgb, var(--surface) 70%, var(--bg-soft)); }
  .chapter-rail nav button.active { border-color: var(--line); box-shadow: inset 2px 0 var(--accent); background: color-mix(in srgb, var(--accent) 7%, var(--surface)); }
  .chapter-rail nav small, .help, .editor-heading span { color: var(--text-soft); font-size: .78rem; }
  .outline { max-height: 200px; overflow: auto; padding-left: 1.2rem; font-size: .8rem; color: var(--text-soft); }
  .outline li { margin-bottom: .45rem; }
  .outline li.done { color: var(--ok); }
  .manuscript-sheet { display: flex; min-height: 70vh; flex-direction: column; gap: .55rem; padding: clamp(1.1rem, 3vw, 2rem); border-color: #d7cdb8; border-radius: 3px; background: #f7f2e8; color: #2c2430; box-shadow: var(--shadow-1); }
  .manuscript-sheet label { font-weight: 650; }
  .sheet-heading { display: flex; justify-content: space-between; align-items: start; gap: 1rem; }
  .sheet-heading > div { min-width: 0; flex: 1; }
  .sheet-heading .eyebrow { color: #716678; }
  .sheet-heading input, .goal-input { width: 100%; box-sizing: border-box; padding: .35rem 0; border: 0; border-bottom: 1px solid #cfc4b1; border-radius: 0; outline-offset: 3px; color: #2c2430; background: transparent; font: 600 1.2rem var(--font-serif); }
  .goal-input { min-height: 2.8rem; resize: vertical; font: 400 .9rem var(--font-sans); }
  .word-count { display: grid; justify-items: end; color: #44384a; font: 600 1.25rem var(--font-serif); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .word-count small { color: #716678; font: 400 .7rem var(--font-sans); }
  .editor-heading { display: flex; justify-content: space-between; gap: .5rem; align-items: baseline; margin-top: .3rem; }
  .editor-heading span { color: #716678; }
  .manuscript { flex: 1; min-height: 52vh; padding: .5rem 0; border: 0; border-radius: 0; outline-offset: 3px; color: #2c2430; background: transparent; line-height: 1.85; font-family: var(--font-serif); font-size: calc(1.05rem * var(--text-scale)); }
  .manuscript::placeholder { color: #786f7b; }
  .manuscript-sheet .help { margin: 0; padding-top: .6rem; border-top: 1px solid #d7cdb8; color: #716678; font-size: .75rem; }
  .empty-sheet { margin: auto; max-width: 34ch; color: #716678; text-align: center; }
  .tools-panel { display: flex; flex-direction: column; gap: .55rem; }
  .tool-heading h3 { margin: 0; font-size: 1.15rem; }
  button { min-height: 40px; padding: .5rem .65rem; color: var(--text); background: transparent; border: 1px solid var(--line); border-radius: var(--radius-sm); font: inherit; font-size: .82rem; text-align: left; cursor: pointer; }
  button:hover:not(:disabled) { background: color-mix(in srgb, var(--surface) 65%, var(--bg-soft)); }
  button:disabled { opacity: .55; cursor: not-allowed; }
  .tools-panel > button { width: 100%; text-align: center; }
  button.primary { color: var(--accent-ink); background: var(--accent); border-color: var(--accent); font-weight: 700; }
  button.primary:hover:not(:disabled) { filter: brightness(1.04); background: var(--accent); }
  .revision-tools, .export-tools, .voice-tools { padding-top: .6rem; border-top: 1px solid var(--line); }
  .revision-tools h4, .export-tools h4, .voice-tools h4 { margin: 0 0 .3rem; font-family: var(--font-sans); font-size: .82rem; }
  .revision-tools p { margin: 0 0 .5rem; color: var(--text-soft); font-size: .72rem; }
  .revision-grid { display: grid; grid-template-columns: repeat(2, minmax(0,1fr)); gap: .35rem; }
  .revision-grid button { text-align: center; }
  .wide-button { width: 100%; margin-top: .35rem; text-align: center; }
  .export-grid { display: grid; grid-template-columns: repeat(2, minmax(0,1fr)); gap: .35rem; }
  .export-grid button { text-align: center; }
  .voice-actions { display: grid; grid-template-columns: repeat(2, minmax(0,1fr)); gap: .35rem; }
  .voice-actions button { text-align: center; }
  .voice-mixer { display: grid; gap: .35rem; margin: .6rem 0 0; padding: .55rem; border: 1px solid var(--line); border-radius: var(--radius-sm); }
  .voice-mixer legend { padding-inline: .25rem; color: var(--text-soft); font-size: .72rem; }
  .voice-mixer label { display: grid; grid-template-columns: 4.5rem 1fr; align-items: center; gap: .4rem; color: var(--text-soft); font-size: .72rem; }
  .voice-mixer input { width: 100%; min-width: 0; padding: 0; accent-color: var(--accent); }
  .back { margin-top: 1rem; }
  .notice { color: var(--ok); }
  .error { color: var(--bad); }

  @media(max-width: 1180px) {
    .workspace { grid-template-columns: minmax(180px, 230px) minmax(0,1fr); }
    .tools-panel { grid-column: 1 / -1; display: grid; grid-template-columns: repeat(3, minmax(0,1fr)); align-items: start; }
    .tool-heading { grid-column: 1 / -1; }
    .revision-tools, .export-tools, .voice-tools { min-width: 0; }
  }
  @media(max-width: 760px) {
    .workspace { grid-template-columns: minmax(0,1fr); }
    .chapter-rail { max-height: none; }
    .chapter-rail nav { grid-template-columns: repeat(auto-fit, minmax(145px,1fr)); }
    .manuscript-sheet { min-height: 68vh; }
    .manuscript { min-height: 42vh; }
    .tools-panel { grid-column: auto; grid-template-columns: minmax(0,1fr); }
    .tool-heading { grid-column: auto; }
  }
  @media(max-width: 420px) {
    .sheet-heading { flex-direction: column; }
    .word-count { justify-items: start; }
    .editor-heading { align-items: start; flex-direction: column; }
  }
  @media (prefers-reduced-motion: reduce) { button { transition: none; } }
</style>
