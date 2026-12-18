<script lang="ts">
  import { onMount } from "svelte";
  import { ipc, type Envelope } from "../lib/ipc";
  import { navigate } from "../lib/router.svelte";
  import { sceneBackground } from "../lib/backgrounds";
  import { loadSceneAsset } from "../lib/sceneAsset";
  import { portraitFor } from "../lib/portraits";

  interface Character { id: string; name: string; alive: boolean }
  interface Run { id: string; title: string; mode: string; turn: number; closed: boolean; world: { places: string[]; cast: Character[]; laws: string[] }; log: { id?: string; text: string; speaker?: string }[] }
  interface Roll { dc: number; die: number; band: string; margin: number }
  interface TurnOutput { beats: string[]; events: string[]; facts: string[]; notices: string[]; roll: Roll | null }
  interface OpenResult { run: Run }
  interface TurnResult { run: Run; turn: TurnOutput }
  const intents = [
    { id: "dialogue", label: "Diálogo" },
    { id: "exploration", label: "Exploración" },
    { id: "social", label: "Acción social" },
    { id: "skill", label: "Habilidad" },
    { id: "management", label: "Gestión" },
    { id: "combat", label: "Combate" },
  ];

  let projectId = $state("");
  let run = $state<Run | null>(null);
  let intent = $state("exploration");
  let action = $state("");
  let target = $state("");
  let busy = $state(false);
  let error = $state("");
  let latestTurn = $state<TurnOutput | null>(null);
  let turns = $state<TurnOutput[]>([]);
  let sceneArt = $state("");

  async function updateSceneArt(turnNumber: number) {
    const seed = `${projectId}:turn:${turnNumber}`;
    sceneArt = sceneBackground(seed);
    const asset = await loadSceneAsset(seed, {
      get: async (key) => {
        const response = await ipc<{ mime: string; base64: string }>("visual.asset.get", { key });
        return response.ok ? response.data : null;
      },
      put: async (key, mime, content) => {
        const response = await ipc("visual.asset.put", { key, mime, content });
        if (!response.ok) throw new Error(response.message);
      },
    });
    if (run?.turn === turnNumber) sceneArt = asset;
  }

  async function load() {
    try { projectId = localStorage.getItem("lorevinci.activeProject") ?? ""; }
    catch { projectId = ""; }
    if (!projectId) { error = "Abre primero una obra de rol desde la Biblioteca."; return; }
    busy = true;
    const response: Envelope<OpenResult> = await ipc("project.open", { id: projectId });
    if (response.ok && response.data.run.mode === "play") {
      run = response.data.run;
      void updateSceneArt(run.turn);
    }
    else if (response.ok) error = "La obra seleccionada es de escritura. Abre una obra de rol para jugar.";
    else error = response.message;
    busy = false;
  }

  async function resolveTurn(event: SubmitEvent) {
    event.preventDefault();
    if (!run || busy || !action.trim()) return;
    busy = true; error = "";
    const response: Envelope<TurnResult> = await ipc("turn.resolve", {
      projectId, intent, raw: action.trim(), target: target || undefined,
    });
    if (response.ok) {
      run = response.data.run;
      void updateSceneArt(run.turn);
      latestTurn = response.data.turn;
      turns = [response.data.turn, ...turns].slice(0, 12);
      action = "";
      target = "";
    } else error = response.message;
    busy = false;
  }

  onMount(() => { void load(); });
</script>

<svelte:head><title>Función · LoreVinci</title><meta name="description" content="Juega una partida determinista y local, una acción por turno." /></svelte:head>

<section aria-labelledby="play-title">
  <p class="eyebrow">Partida local · sin LLM</p>
  <div class="title-row"><div><h1 id="play-title">Función</h1><p class="intro">Una acción por turno. El motor aplica reglas y azar reproducible; la sesión queda guardada en este dispositivo.</p></div>{#if run}<span class="turn-count">Turno {run.turn}</span>{/if}</div>

  {#if error}<p class="notice error" role="alert">{error}</p>{/if}
  {#if !run && !busy}
    <div class="empty-state"><h2>No hay una partida abierta</h2><p>Selecciona una obra de rol en la Biblioteca. El manuscrito de escritura no se convierte en partida.</p><button type="button" onclick={() => navigate("library")}>Abrir Biblioteca</button></div>
  {:else if busy && !run}
    <p role="status" aria-live="polite">Abriendo la partida local…</p>
  {:else if run}
    <div class="play-grid">
      <article class="scene" aria-label="Escena actual">
        <figure class="stage-art"><img src={sceneArt} alt="" /><figcaption>Escena {run.turn + 1} · {run.world.places[0] ?? "lugar sin registrar"}</figcaption></figure>
        <div class="scene-copy">
          <span class="scene-kicker">{run.title} · Función local</span>
          {#if latestTurn}
            <div class="latest-turn" aria-live="polite">
              {#each latestTurn.beats as beat}<p>{beat}</p>{/each}
              {#each latestTurn.events as item}<p class="world-event">{item}</p>{/each}
            </div>
          {:else}
            <p class="first-scene">{run.log.find((entry) => entry.speaker === "El Presentador")?.text ?? "El mundo espera tu primera acción."}</p>
          {/if}
          {#if latestTurn?.notices.length}<ul class="notices">{#each latestTurn.notices as notice}<li>{notice}</li>{/each}</ul>{/if}
        </div>
      </article>

      <aside class="world-panel" aria-label="Elenco y estado del mundo">
        <section class="roll-card" aria-labelledby="roll-title"><div class="roll-heading"><h2 id="roll-title">Tirada d100</h2><svg viewBox="0 0 32 32" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.4"><path d="m16 3 11 6.5v13L16 29 5 22.5v-13zM5 9.5l11 7 11-7M16 16.5V29"/><circle cx="16" cy="9" r="1"/><circle cx="10" cy="21" r="1"/><circle cx="22" cy="21" r="1"/></svg></div>
          {#if latestTurn?.roll}<strong class="die-result">{latestTurn.roll.die}</strong><p class="roll-detail">{latestTurn.roll.band} · dificultad {latestTurn.roll.dc} · margen {latestTurn.roll.margin}</p>{:else}<strong class="die-result waiting">—</strong><p class="roll-detail">La tirada se resuelve al realizar una acción.</p>{/if}
        </section>
        <section class="cast-panel" aria-labelledby="cast-title"><h2 id="cast-title">En escena</h2>
          {#if run.world.cast.filter((person) => person.alive).length}
            <ul class="cast-list">{#each run.world.cast.filter((person) => person.alive).slice(0, 8) as person (person.id)}<li><img src={portraitFor(person.name, `${projectId}:${person.name}`)} alt="" /><span>{person.name}</span><span class="alive-mark" aria-label="Presente"></span></li>{/each}</ul>
          {:else}<p>No hay personajes registrados.</p>{/if}
        </section>
        <details class="canon-panel"><summary>Canon de la obra</summary>{#if run.world.laws.length}<ul>{#each run.world.laws.slice(0, 5) as law}<li>{law}</li>{/each}</ul>{:else}<p>El canon todavía no tiene leyes registradas.</p>{/if}</details>
      </aside>
    </div>

    {#if run.closed}
      <p class="notice" role="status">La partida está cerrada. El motor no permite reabrirla.</p>
    {:else}
    <form class="composer" onsubmit={resolveTurn}>
      <h2>Tu acción</h2>
      <label for="intent">Tipo de acción</label>
      <select id="intent" bind:value={intent} disabled={busy}>{#each intents as option}<option value={option.id}>{option.label}</option>{/each}</select>
      <label for="action">¿Qué haces?</label>
      <textarea id="action" bind:value={action} rows="3" maxlength="500" placeholder="Describe una acción concreta." required disabled={busy}></textarea>
      {#if run.world.places.length || run.world.cast.length}
        <label for="target">Objetivo específico <span>(opcional)</span></label>
        <select id="target" bind:value={target} disabled={busy}>
          <option value="">Sin objetivo declarado</option>
          {#each run.world.places as place}<option value={place}>{place}</option>{/each}
          {#each run.world.cast.filter((person) => person.alive) as person (person.id)}<option value={person.id}>{person.name}</option>{/each}
        </select>
      {/if}
      <div class="composer-footer"><p>Se resolverá y guardará localmente. No se enviará el texto a ningún servicio.</p><button type="submit" disabled={busy || !action.trim()}>{busy ? "Resolviendo…" : "Resolver turno"}</button></div>
    </form>
    {/if}

    {#if turns.length > 1}
      <section class="history" aria-labelledby="history-title"><h2 id="history-title">Turnos recientes</h2><ol>{#each turns.slice(1) as turn, index}<li><strong>Turno {run.turn - index - 1}</strong>{#each turn.beats as beat}<p>{beat}</p>{/each}</li>{/each}</ol></section>
    {/if}
  {/if}
</section>

<style>
  section { width: min(100%, 1280px); }
  h1, h2 { font-family: var(--font-serif); }
  h1 { margin: 0; }
  h2 { margin-top: 0; }
  .eyebrow { color: var(--text-soft); text-transform: uppercase; letter-spacing: 0.1em; font-size: 0.72rem; font-weight: 700; }
  .intro, .composer-footer p { color: var(--text-soft); }
  .title-row { display: flex; justify-content: space-between; align-items: center; gap: 1rem; }
  .turn-count { flex: none; padding: 0.4rem 0.75rem; border: 1px solid var(--line); border-radius: var(--radius-full); color: var(--text-soft); font-variant-numeric: tabular-nums; }
  .play-grid { display: grid; grid-template-columns: minmax(0, 1fr) minmax(240px, 300px); gap: 0.8rem; margin: 1.25rem 0; align-items: stretch; }
  .scene, aside, .composer, .history, .empty-state { min-width: 0; padding: clamp(1rem, 3vw, 1.5rem); border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  .scene { position: relative; display: flex; align-items: end; min-height: min(62vh, 560px); overflow: hidden; padding: 0; isolation: isolate; background: var(--bg-soft); }
  .stage-art { position: absolute; z-index: 0; inset: 0; margin: 0; }
  .stage-art img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .stage-art::after { position: absolute; inset: 0; content: ""; background: linear-gradient(180deg, rgb(27 16 34 / .08) 15%, rgb(27 16 34 / .35) 48%, rgb(27 16 34 / .92) 100%); }
  .stage-art figcaption { position: absolute; top: .8rem; left: .8rem; padding: .3rem .55rem; border: 1px solid rgb(244 236 249 / .32); border-radius: var(--radius-full); color: #f4ecf9; background: rgb(27 16 34 / .54); font-size: .74rem; backdrop-filter: blur(8px); }
  .scene-copy { position: relative; z-index: 1; width: min(90%, 760px); max-height: 64%; overflow: auto; margin: 0 0 1.1rem 1.1rem; padding: clamp(.9rem, 2.4vw, 1.35rem); border: 1px solid rgb(244 236 249 / .3); border-radius: var(--radius-md); color: var(--text); background: color-mix(in srgb, var(--bg) 84%, transparent); backdrop-filter: blur(10px); }
  .scene-kicker { display: block; margin-bottom: .55rem; color: var(--text-soft); font-size: .7rem; font-weight: 700; letter-spacing: .1em; text-transform: uppercase; }
  .first-scene, .latest-turn { max-width: 66ch; margin: 0; font-family: var(--font-serif); font-size: clamp(1rem, 1.4vw, 1.2rem); line-height: 1.75; }
  .latest-turn p { margin: .35rem 0; }
  .world-event { padding-left: 0.75rem; border-left: 2px solid var(--accent); color: var(--text-soft); font: 0.88rem var(--font-sans); }
  .notices { color: var(--warn); font-size: .82rem; }
  .world-panel { display: flex; flex-direction: column; gap: .7rem; padding: .7rem !important; }
  .roll-card, .cast-panel, .canon-panel { padding: .85rem; border: 1px solid var(--line); border-radius: var(--radius-sm); background: color-mix(in srgb, var(--bg-soft) 70%, var(--surface)); }
  .roll-heading { display: flex; align-items: center; justify-content: space-between; gap: .5rem; }
  .roll-heading h2, .cast-panel h2 { margin: 0; font-size: 1rem; }
  .roll-heading svg { width: 27px; height: 27px; color: var(--text-soft); }
  .die-result { display: block; margin: .4rem 0 0; color: var(--accent); font: 500 clamp(2.2rem, 4vw, 3rem) var(--font-serif); font-variant-numeric: tabular-nums; }
  .die-result.waiting { color: var(--text-soft); }
  .roll-detail { margin: 0; color: var(--text-soft); font-size: .78rem; }
  .cast-list { display: grid; gap: .4rem; max-height: 230px; overflow: auto; margin: .6rem 0 0; padding: 0; list-style: none; }
  .cast-list li { display: grid; grid-template-columns: 32px minmax(0,1fr) auto; align-items: center; gap: .5rem; margin: 0; font-size: .82rem; }
  .cast-list img { width: 30px; height: 30px; border: 1px solid var(--line); border-radius: 50%; background: var(--surface); }
  .cast-list span { overflow-wrap: anywhere; }
  .alive-mark { width: .42rem; height: .42rem; border-radius: 50%; background: var(--ok); }
  .canon-panel summary { cursor: pointer; font-family: var(--font-serif); font-weight: 600; }
  .canon-panel ul { margin-bottom: 0; padding-left: 1.2rem; color: var(--text-soft); font-size: .78rem; }
  .canon-panel li { margin: .4rem 0; }
  .canon-panel p { margin: .5rem 0 0; color: var(--text-soft); font-size: .8rem; }
  .composer { display: grid; gap: 0.65rem; }
  label { font-weight: 650; }
  label span { color: var(--text-soft); font-weight: 400; }
  textarea, select { width: 100%; min-height: 44px; padding: 0.65rem; border: 1px solid var(--line); border-radius: var(--radius-sm); color: var(--text); background: var(--bg); font: inherit; }
  textarea { resize: vertical; }
  .composer-footer { display: flex; align-items: center; justify-content: space-between; gap: 1rem; }
  .composer-footer p { margin: 0; font-size: 0.85rem; }
  button { min-height: 44px; padding: 0.6rem 0.9rem; border: 1px solid var(--accent); border-radius: var(--radius-sm); color: var(--accent-ink); background: var(--accent); font: inherit; font-weight: 700; cursor: pointer; }
  button:disabled { opacity: 0.6; cursor: not-allowed; }
  .history { margin-top: 1rem; }
  .history li { padding: 0.7rem 0; border-top: 1px solid var(--line); }
  .history p { margin: 0.25rem 0; font-family: var(--font-serif); }
  .empty-state { max-width: 700px; margin-top: 1.5rem; }
  .notice { padding: 0.8rem; border: 1px solid var(--bad); border-radius: var(--radius-sm); }
  @media(max-width: 760px) {
    .play-grid { grid-template-columns: 1fr; }
    .scene { min-height: min(58vh, 520px); }
    .scene-copy { width: calc(100% - 1.5rem); margin: 0 .75rem .75rem; max-height: 62%; }
  }
  @media(max-width: 520px) {
    .title-row, .composer-footer { align-items: stretch; flex-direction: column; }
    .turn-count { align-self: flex-start; }
    .composer-footer button { width: 100%; }
    .scene { min-height: 460px; }
  }
  @media(prefers-reduced-motion: reduce) { .stage-art img { scroll-behavior: auto; } }
</style>
