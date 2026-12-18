<script lang="ts">
  import { onMount } from "svelte";
  import { ipc, type Envelope } from "../lib/ipc";
  import { navigate } from "../lib/router.svelte";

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

  let projectId = "";
  let run = $state<Run | null>(null);
  let intent = $state("exploration");
  let action = $state("");
  let target = $state("");
  let busy = $state(false);
  let error = $state("");
  let latestTurn = $state<TurnOutput | null>(null);
  let turns = $state<TurnOutput[]>([]);

  async function load() {
    try { projectId = localStorage.getItem("lorevinci.activeProject") ?? ""; }
    catch { projectId = ""; }
    if (!projectId) { error = "Abre primero una obra de rol desde la Biblioteca."; return; }
    busy = true;
    const response: Envelope<OpenResult> = await ipc("project.open", { id: projectId });
    if (response.ok && response.data.run.mode === "play") run = response.data.run;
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
      <article class="scene">
        <h2>{run.title}</h2>
        <p class="scene-meta">Escena {run.turn + 1} · {run.world.places[0] ?? "lugar sin registrar"}</p>
        {#if latestTurn}
          <div class="latest-turn" aria-live="polite">
            {#if latestTurn.roll}<p class="roll">Resultado: {latestTurn.roll.band} · dificultad {latestTurn.roll.dc} · margen {latestTurn.roll.margin}</p>{/if}
            {#each latestTurn.beats as beat}<p>{beat}</p>{/each}
            {#each latestTurn.events as item}<p class="world-event">{item}</p>{/each}
          </div>
        {:else}
          <p class="first-scene">{run.log.find((entry) => entry.speaker === "El Presentador")?.text ?? "El mundo espera tu primera acción."}</p>
        {/if}
        {#if latestTurn?.notices.length}<ul class="notices">{#each latestTurn.notices as notice}<li>{notice}</li>{/each}</ul>{/if}
      </article>

      <aside aria-label="Estado del mundo">
        <h2>Canon</h2>
        {#if run.world.laws.length}<ul>{#each run.world.laws.slice(0, 5) as law}<li>{law}</li>{/each}</ul>{:else}<p>El canon todavía no tiene leyes registradas.</p>{/if}
        <h3>En escena</h3>
        {#if run.world.cast.filter((person) => person.alive).length}
          <ul>{#each run.world.cast.filter((person) => person.alive).slice(0, 8) as person (person.id)}<li>{person.name}</li>{/each}</ul>
        {:else}<p>No hay personajes registrados.</p>{/if}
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
  section { width: min(100%, 1120px); }
  h1, h2, h3 { font-family: var(--font-serif); }
  h1 { margin: 0; }
  h2 { margin-top: 0; }
  .eyebrow { color: var(--accent); text-transform: uppercase; letter-spacing: 0.08em; font-size: 0.78rem; font-weight: 700; }
  .intro, .scene-meta, .composer-footer p { color: var(--text-soft); }
  .title-row { display: flex; justify-content: space-between; align-items: center; gap: 1rem; }
  .turn-count { flex: none; padding: 0.4rem 0.75rem; border: 1px solid var(--line); border-radius: var(--radius-full); color: var(--text-soft); font-variant-numeric: tabular-nums; }
  .play-grid { display: grid; grid-template-columns: minmax(0, 1.7fr) minmax(230px, 0.8fr); gap: 1rem; margin: 1.25rem 0; }
  .scene, aside, .composer, .history, .empty-state { min-width: 0; padding: clamp(1rem, 3vw, 1.5rem); border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  .scene { min-height: 15rem; }
  .scene-meta { font-size: 0.9rem; }
  .first-scene { max-width: 65ch; font-family: var(--font-serif); font-size: 1.15rem; line-height: 1.8; }
  .latest-turn { max-width: 72ch; font-family: var(--font-serif); font-size: 1.08rem; line-height: 1.8; }
  .roll { color: var(--accent); font: 600 0.9rem var(--font-sans); }
  .world-event { padding-left: 0.75rem; border-left: 2px solid var(--accent); color: var(--text-soft); font: 0.92rem var(--font-sans); }
  aside ul { padding-left: 1.2rem; }
  aside li { margin: 0.5rem 0; overflow-wrap: anywhere; }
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
  .notices { color: var(--warn); }
  @media(max-width: 760px) { .play-grid { grid-template-columns: 1fr; } }
  @media(max-width: 520px) { .title-row, .composer-footer { align-items: stretch; flex-direction: column; } .turn-count { align-self: flex-start; } .composer-footer button { width: 100%; } }
</style>
