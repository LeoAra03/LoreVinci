<script lang="ts">
  import { onMount } from "svelte";
  import { ipc, type Envelope } from "../lib/ipc";
  import { navigate } from "../lib/router.svelte";
  import { sceneBackground } from "../lib/backgrounds";
  import { loadSceneAsset } from "../lib/sceneAsset";
  import { portraitFor } from "../lib/portraits";

  interface Character { id: string; name: string; role: string; alive: boolean; traits: { want: string; fear: string }; agenda: { text: string; done: boolean }[] }
  interface Run { id: string; title: string; mode: string; turn: number; world: { title: string; premise: string; genre: string; laws: string[]; places: string[]; cast: Character[]; events: { at: number; text: string }[]; clocks: { key: string; n: number; max: number }[] } }
  interface OpenResult { run: Run }

  let projectId = $state("");
  let run = $state<Run | null>(null);
  let background = $state("");
  let error = $state("");
  let busy = $state(false);

  async function load() {
    try { projectId = localStorage.getItem("lorevinci.activeProject") ?? ""; }
    catch { projectId = ""; }
    if (!projectId) { error = "Selecciona una obra desde la Biblioteca para consultar su mundo."; return; }
    busy = true;
    const response: Envelope<OpenResult> = await ipc("project.open", { id: projectId });
    if (!response.ok) error = response.message;
    else if (response.data.run.mode !== "play") error = "La obra seleccionada es un manuscrito. Ábrela desde Estudio.";
    else {
      run = response.data.run;
      const seed = `${projectId}:${response.data.run.world.title}`;
      background = sceneBackground(seed);
      background = await loadSceneAsset(seed, {
        get: async (key) => {
          const cached = await ipc<{ mime: string; base64: string }>("visual.asset.get", { key });
          return cached.ok ? cached.data : null;
        },
        put: async (key, mime, content) => {
          const stored = await ipc("visual.asset.put", { key, mime, content });
          if (!stored.ok) throw new Error(stored.message);
        },
      });
    }
    busy = false;
  }

  onMount(() => { void load(); });
</script>

<svelte:head><title>MundoRol · LoreVinci</title><meta name="description" content="Consulta el mundo, sus leyes y personajes antes de jugar." /></svelte:head>

<section aria-labelledby="world-title">
  <p class="eyebrow">Atlas local · sin LLM</p>
  {#if error}<p class="notice error" role="alert">{error}</p>{/if}
  {#if busy && !run}<p role="status" aria-live="polite">Abriendo el mundo desde el almacén local…</p>{/if}
  {#if !run && !busy}
    <div class="empty-state"><h1 id="world-title">MundoRol</h1><p>Abre una obra de rol para consultar su mundo y elenco.</p><button type="button" onclick={() => navigate("library")}>Abrir Biblioteca</button></div>
  {:else if run}
    <header class="world-hero" style={`--world-art: url("${background}")`}>
      <div class="hero-copy"><p class="eyebrow">{run.world.genre || "Mundo compilado"}</p><h1 id="world-title">{run.world.title || run.title}</h1><p>{run.world.premise}</p><button type="button" onclick={() => navigate("play")}>Continuar a la partida</button></div>
      <span class="turn-count">Turno {run.turn}</span>
    </header>

    {#if run.world.clocks.length}
      <section aria-labelledby="clocks-title"><h2 id="clocks-title">Relojes activos</h2><div class="clocks">{#each run.world.clocks as clock (clock.key)}<article><div><strong>{clock.key}</strong><span>{clock.n} / {clock.max}</span></div><progress value={clock.n} max={clock.max} aria-label={`${clock.key}: ${clock.n} de ${clock.max}`}></progress></article>{/each}</div></section>
    {/if}

    <div class="world-grid">
      <section aria-labelledby="laws-title"><h2 id="laws-title">Leyes del mundo</h2>{#if run.world.laws.length}<ol>{#each run.world.laws as law}<li>{law}</li>{/each}</ol>{:else}<p>No hay leyes de canon registradas.</p>{/if}</section>
      <section aria-labelledby="places-title"><h2 id="places-title">Lugares</h2>{#if run.world.places.length}<ul>{#each run.world.places as place}<li>{place}</li>{/each}</ul>{:else}<p>No hay lugares registrados.</p>{/if}</section>
    </div>

    <section aria-labelledby="cast-title"><h2 id="cast-title">Personajes</h2>{#if run.world.cast.length}
      <div class="cast-grid">{#each run.world.cast.filter((person) => person.alive) as person (person.id)}<article class="character"><img src={portraitFor(person.name, `${projectId}:${person.id}`)} alt="" /><div><h3>{person.name}</h3><p>{person.role}</p>{#if person.traits.want}<p><strong>Deseo:</strong> {person.traits.want}</p>{/if}{#if person.traits.fear}<p><strong>Temor:</strong> {person.traits.fear}</p>{/if}{#if person.agenda.length}<details><summary>Agenda</summary><ol>{#each person.agenda as step}<li>{step.text}</li>{/each}</ol></details>{/if}</div></article>{/each}</div>
    {:else}<p>El elenco aún no está registrado.</p>{/if}</section>
  {/if}
</section>

<style>
  section { width: min(100%, 1100px); }
  h1, h2, h3 { font-family: var(--font-serif); }
  h2 { margin: 1.5rem 0 0.7rem; }
  .eyebrow { color: var(--text-soft); font-size: 0.72rem; font-weight: 700; letter-spacing: 0.1em; text-transform: uppercase; }
  .world-hero { min-height: 17rem; display: flex; align-items: end; justify-content: space-between; gap: 1rem; padding: clamp(1.2rem, 4vw, 2.2rem); border: 1px solid var(--line); border-radius: var(--radius-lg); background-image: var(--world-art); background-position: center; background-size: cover; }
  .world-hero > .hero-copy { max-width: 65ch; padding: 1rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: color-mix(in srgb, var(--bg) 94%, transparent); backdrop-filter: blur(8px); }
  .world-hero h1 { margin: 0.3rem 0; font-size: clamp(1.8rem, 5vw, 3rem); }
  .world-hero p:not(.eyebrow) { color: var(--text-soft); }
  .turn-count { flex: none; padding: 0.4rem 0.75rem; border: 1px solid var(--line); border-radius: var(--radius-full); font-variant-numeric: tabular-nums; }
  button { min-height: 44px; padding: 0.6rem 0.9rem; border: 1px solid var(--accent); border-radius: var(--radius-sm); color: var(--accent-ink); background: var(--accent); font: inherit; font-weight: 700; cursor: pointer; }
  .world-grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 1rem; }
  .world-grid section, .clocks article, .character, .empty-state { padding: 1rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  li { margin-block: 0.4rem; overflow-wrap: anywhere; }
  .clocks { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 220px), 1fr)); gap: 0.6rem; }
  .clocks article > div { display: flex; justify-content: space-between; gap: 0.5rem; }
  .clocks span { color: var(--text-soft); font-variant-numeric: tabular-nums; }
  progress { width: 100%; height: 0.5rem; margin-top: 0.75rem; accent-color: var(--accent); }
  .cast-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 290px), 1fr)); gap: 0.75rem; }
  .character { display: flex; align-items: flex-start; gap: 0.8rem; min-width: 0; }
  .character img { width: 3.5rem; height: 3.5rem; flex: none; border-radius: 50%; border: 1px solid var(--line); }
  .character h3, .character p { margin: 0 0 0.3rem; overflow-wrap: anywhere; }
  .character p { color: var(--text-soft); font-size: 0.9rem; }
  details { margin-top: 0.5rem; }
  summary { cursor: pointer; }
  .empty-state { max-width: 680px; margin-top: 1rem; }
  .notice { padding: 0.8rem; border: 1px solid var(--bad); border-radius: var(--radius-sm); }
  @media(max-width: 680px) { .world-grid { grid-template-columns: 1fr; } .world-hero { min-height: 14rem; align-items: stretch; flex-direction: column; } .turn-count { align-self: start; } }
</style>
