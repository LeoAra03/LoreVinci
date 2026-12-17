<script lang="ts">
  import { onMount } from "svelte";
  import { ipc, type Envelope } from "../lib/ipc";
  import { navigate } from "../lib/router.svelte";
  import { sceneBackground, sceneCacheKey } from "../lib/backgrounds";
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
    const localImage = sceneBackground(seed);
    backgroundUrl = localImage;
    const key = sceneCacheKey(seed);
    const cached = await ipc<{ mime: string; base64: string }>("visual.asset.get", { key });
    if (selected !== id) return;
    if (cached.ok) {
      backgroundUrl = `data:${cached.data.mime};base64,${cached.data.base64}`;
      return;
    }
    const encodedSvg = localImage.slice(localImage.indexOf(",") + 1);
    try {
      const content = decodeURIComponent(encodedSvg);
      await ipc("visual.asset.put", { key, mime: "image/svg+xml", content });
    } catch { /* el fondo en memoria sigue disponible si falla la caché persistente */ }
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

  function syncRun(next: Run) {
    run = next;
    const active = next.chapters.find((item) => item.id === selected) ?? next.chapters[0];
    if (active) loadChapter(active.id);
  }

  async function load() {
    projectId = localStorage.getItem("lorevinci.activeProject") ?? "";
    if (!projectId) { error = "Abre una obra de tipo Estudio desde la Biblioteca para comenzar."; return; }
    const response: Envelope<{ run: Run }> = await ipc("studio.get", { projectId });
    if (response.ok) { run = response.data.run; loadChapter(run.chapters[0]?.id ?? ""); }
    else error = response.message;
  }

  async function save() {
    if (!run || !chapter || busy) return;
    busy = true; error = ""; message = "";
    const paragraphs = manuscript.split(/\n\s*\n/u).map((part) => part.trim()).filter(Boolean);
    const response: Envelope<{ run: Run }> = await ipc("studio.chapter.save", {
      projectId, chapterId: chapter.id, title: chapterTitle, goal, paragraphs,
    });
    if (response.ok) { syncRun(response.data.run); message = "Capítulo guardado localmente."; }
    else error = response.message;
    busy = false;
  }

  async function generate() {
    if (!run || !chapter || busy) return;
    busy = true; error = "";
    const paragraphs = manuscript.split(/\n\s*\n/u).map((part) => part.trim()).filter(Boolean);
    const response: Envelope<{ run: Run; text: string }> = await ipc("studio.chapter.draft", { projectId, chapterId: chapter.id, title: chapterTitle, goal, paragraphs });
    if (response.ok) { undoText = manuscript; syncRun(response.data.run); message = "Borrador generado sin conexión. Puedes deshacerlo."; }
    else error = response.message;
    busy = false;
  }

  async function revise(operation: string) {
    if (!run || !chapter || busy) return;
    busy = true; error = "";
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

  async function exportManuscript(format: "md" | "html" | "epub") {
    if (!projectId || busy) return;
    busy = true; error = "";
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

  onMount(() => { void load(); return () => stopSpeaking(); });
</script>

<svelte:head><title>Estudio · LoreVinci</title></svelte:head>

<section aria-labelledby="ruta-title">
  <p class="eyebrow">Edición local · sin LLM</p>
  <h1 id="ruta-title">Estudio</h1>
  <p class="prose">Esquema, capítulos y revisiones reversibles. Las sugerencias procedurales funcionan sin red; el guardado permanece en esta instalación.</p>
  {#if error}<p class="notice error" role="alert">{error}</p>{/if}
  {#if message}<p class="notice" role="status" aria-live="polite">{message}</p>{/if}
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
      <aside aria-label="Esquema y capítulos">
        <h3>Esquema</h3>
        <ol class="outline">{#each run.outline as beat}<li class:done={beat.done}>{beat.text}</li>{/each}</ol>
        <h3>Capítulos</h3>
        <nav>{#each run.chapters as item (item.id)}<button class:active={selected === item.id} type="button" onclick={() => { undoText = null; loadChapter(item.id); }}>{item.title}<small>{item.status} · {item.paragraphs.join(" ").trim().split(/\s+/u).filter(Boolean).length} palabras</small></button>{/each}</nav>
      </aside>
      <article>
        {#if chapter}
          <label for="chapter-title">Título del capítulo</label><input id="chapter-title" bind:value={chapterTitle} maxlength="160" />
          <label for="chapter-goal">Objetivo narrativo</label><textarea id="chapter-goal" bind:value={goal} rows="2" maxlength="1000"></textarea>
          <div class="editor-heading"><label for="manuscript">Manuscrito</label><span>{words} palabras · meta {chapter.target}</span></div>
          <textarea id="manuscript" class="manuscript" bind:this={manuscriptEditor} bind:value={manuscript} spellcheck="true" placeholder="Escribe aquí. Separa los párrafos con una línea en blanco." aria-describedby="editor-help"></textarea>
          <p id="editor-help" class="help">Las separaciones en blanco se conservan como párrafos. No se envía texto a ningún servicio.</p>
          <div class="actions">
            <button type="button" class="primary" onclick={save} disabled={busy}>{busy ? "Procesando…" : "Guardar capítulo"}</button>
            <button type="button" onclick={generate} disabled={busy}>Continuar con borrador local</button>
            <button type="button" onclick={() => revise("polish")} disabled={busy || !manuscript.trim()}>Pulir</button>
            <button type="button" onclick={() => revise("tighten")} disabled={busy || !manuscript.trim()}>Reducir</button>
            <button type="button" onclick={() => revise("expand")} disabled={busy || !manuscript.trim()}>Expandir</button>
            <button type="button" onclick={() => revise("reframe")} disabled={busy || !manuscript.trim()}>Reescribir</button>
            <button type="button" onclick={undo} disabled={undoText === null}>Deshacer sugerencia</button>
            <button type="button" onclick={readAloud} disabled={!manuscript.trim()}>Leer en voz alta</button>
            <button type="button" onclick={() => { pauseSpeaking(); message = "Lectura pausada."; }}>Pausar voz</button>
            <button type="button" onclick={() => { resumeSpeaking(); message = "Lectura reanudada."; }}>Reanudar voz</button>
            <button type="button" onclick={() => { stopSpeaking(); message = "Lectura detenida."; }}>Detener voz</button>
            <button type="button" onclick={() => exportManuscript("md")} disabled={busy}>Exportar Markdown</button>
            <button type="button" onclick={() => exportManuscript("epub")} disabled={busy}>Exportar EPUB</button>
            <button type="button" onclick={() => exportManuscript("html")} disabled={busy}>Exportar HTML / imprimir</button>
          </div>
          <p class="help">Pulir, reducir, expandir y reescribir actúan sobre la selección si hay texto marcado; si no, sobre el capítulo. Son deterministas, se guardan localmente y Deshacer restaura la versión anterior.</p>
          <fieldset class="voice-mixer"><legend>Voz del sistema (opcional)</legend>
            <label>Velocidad <input type="range" min="0.5" max="2" step="0.1" bind:value={speechRate} /></label>
            <label>Tono <input type="range" min="0" max="2" step="0.1" bind:value={speechPitch} /></label>
            <label>Volumen <input type="range" min="0" max="1" step="0.1" bind:value={speechVolume} /></label>
          </fieldset>
        {:else}<p>Esta obra todavía no tiene capítulos.</p>{/if}
      </article>
    </div>
    <button type="button" class="back" onclick={() => navigate("library")}>Volver a la Biblioteca</button>
  {/if}
</section>

<style>
  section { max-width: 1200px; }
  h1, h2, h3 { font-family: var(--font-serif); }
  .eyebrow { color: var(--accent); text-transform: uppercase; letter-spacing: .06em; font-size: .78rem; }
  .scene-card { height: 120px; position: relative; overflow: hidden; margin: .5rem 0 1rem; border-radius: var(--radius-md); border: 1px solid var(--line); background: var(--bg-soft); }
  .scene-card img { width: 100%; height: 100%; object-fit: cover; display: block; }
  .scene-card figcaption { position: absolute; left: .75rem; bottom: .65rem; color: white; text-shadow: 0 1px 4px #000; font-size: .85rem; }
  .portraits { display: flex; gap: .75rem; overflow-x: auto; margin-bottom: 1rem; }
  .portraits figure { display: grid; justify-items: center; gap: .25rem; margin: 0; font-size: .8rem; }
  .portraits img { width: 54px; height: 54px; border-radius: 50%; border: 1px solid var(--line); }
  .workspace { display: grid; grid-template-columns: minmax(220px, 300px) minmax(0, 1fr); gap: 1.25rem; margin-top: 1rem; }
  aside, article { min-width: 0; padding: 1rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  nav { display: grid; gap: .45rem; }
  nav button { display: grid; gap: .25rem; text-align: left; padding: .65rem; color: var(--text); background: transparent; border: 1px solid var(--line); border-radius: var(--radius-sm); font: inherit; cursor: pointer; }
  nav button.active { border-color: var(--accent); box-shadow: inset 3px 0 var(--accent); }
  nav small, .help, .editor-heading span { color: var(--text-soft); font-size: .85rem; }
  .outline { padding-left: 1.3rem; font-size: .9rem; }
  .outline li { margin-bottom: .55rem; }
  .outline li.done { color: var(--ok); }
  article { display: grid; align-content: start; gap: .55rem; }
  label { font-weight: 650; }
  input, textarea { width: 100%; box-sizing: border-box; padding: .7rem; color: var(--text); background: var(--bg); border: 1px solid var(--line); border-radius: var(--radius-sm); font: inherit; }
  textarea { resize: vertical; }
  .manuscript { min-height: 48vh; line-height: 1.75; font-family: var(--font-serif); font-size: 1.05rem; }
  .editor-heading { display: flex; justify-content: space-between; gap: .5rem; align-items: baseline; }
  .actions { display: flex; gap: .45rem; flex-wrap: wrap; margin-top: .5rem; }
  .voice-mixer { display: flex; flex-wrap: wrap; gap: .75rem; border: 1px solid var(--line); border-radius: var(--radius-sm); }
  .voice-mixer label { display: grid; grid-template-columns: auto minmax(90px, 150px); align-items: center; gap: .5rem; font-size: .85rem; }
  .voice-mixer input { padding: 0; border: 0; }
  button { padding: .5rem .75rem; color: var(--text); background: var(--bg); border: 1px solid var(--line); border-radius: var(--radius-sm); font: inherit; cursor: pointer; }
  button:disabled { opacity: .55; cursor: not-allowed; }
  button.primary { color: var(--accent-ink); background: var(--accent); border-color: var(--accent); font-weight: 650; }
  .back { margin-top: 1rem; }
  .notice { color: var(--ok); }
  .error { color: var(--bad); }
  @media(max-width: 800px) { .workspace { grid-template-columns: 1fr; } .manuscript { min-height: 36vh; } }
</style>
