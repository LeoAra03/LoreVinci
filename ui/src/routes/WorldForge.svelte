<script lang="ts">
  import { ipc, type Envelope, type ProjectSummary } from "../lib/ipc";

  interface WorldResult {
    genre: string;
    epoch: string;
    domains: string[];
    places: { id: string; name: string; kind: string; biome: string; resource: string; elevation: number }[];
    rivers: { id: string; name: string; reaches_sea: boolean }[];
    history: { id: string; year: number; text: string; active_grudge: boolean; deadline_turns: number | null }[];
    factions: { id: string; name: string; type: string; goal: string; method: string; resource: string; rift: string }[];
    cast: { id: string; name: string; archetype: string; faction_id: string; register: string; tic: string; desire: string; fear: string; secret: string; agenda: string[] }[];
    conflicts: { axis: string; trigger: string; deadline_turns: number; active: boolean }[];
    map_svg: string;
    seal_hash: string;
    sources: string;
  }
  interface CompileData { project: ProjectSummary; world: WorldResult }

  let topic = $state("");
  let title = $state("");
  let seed = $state(crypto.randomUUID());
  let busy = $state(false);
  let error = $state("");
  let result = $state<CompileData | null>(null);
  let mapUrl = $derived(result ? `data:image/svg+xml;charset=utf-8,${encodeURIComponent(result.world.map_svg)}` : "");

  async function compile() {
    if (!topic.trim() || busy) return;
    busy = true;
    error = "";
    result = null;
    const response: Envelope<CompileData> = await ipc("world.compile", {
      topic: topic.trim(),
      title: title.trim() || undefined,
      player: "Tú",
      seed,
    });
    if (response.ok) {
      result = response.data;
    } else {
      error = response.message;
    }
    busy = false;
  }
</script>

<svelte:head>
  <title>Forja de mundos · LoreVinci</title>
</svelte:head>

<section aria-labelledby="ruta-title">
  <h1 id="ruta-title">Forja de mundos</h1>
  <p class="prose">Escribe una idea y el compilador local preparará geografía, historia, facciones y elenco. La misma semilla produce el mismo mundo; no se necesita conexión.</p>

  <form onsubmit={(event) => { event.preventDefault(); void compile(); }}>
    <label for="world-topic">Tópico</label>
    <textarea id="world-topic" bind:value={topic} rows="3" maxlength="240" placeholder="Una ciudad medieval construida alrededor de un río que recuerda los nombres" required></textarea>
    <label for="world-title">Título <span>(opcional)</span></label>
    <input id="world-title" bind:value={title} maxlength="100" placeholder="Se propone el tópico como título" />
    <label for="world-seed">Semilla determinista</label>
    <div class="seed-row">
      <input id="world-seed" bind:value={seed} required />
      <button type="button" class="secondary" onclick={() => seed = crypto.randomUUID()}>Nueva semilla</button>
    </div>
    <button type="submit" disabled={busy || !topic.trim()}>{busy ? "Compilando mundo…" : "Compilar y guardar mundo"}</button>
  </form>

  {#if error}
    <p class="notice error" role="alert">{error}</p>
  {/if}

  {#if result}
    <section class="compiled" aria-live="polite" aria-labelledby="compiled-title">
      <div class="heading-row">
        <div>
          <p class="eyebrow">Mundo sellado · {result.world.seal_hash}</p>
          <h2 id="compiled-title">{result.project.title}</h2>
          <p>{result.world.genre} · {result.world.epoch} · {result.world.domains.join(", ") || "sin dominios elementales"}</p>
        </div>
        <span class="saved">Guardado en biblioteca</span>
      </div>

      <figure>
        <img src={mapUrl} alt={`Mapa determinista de ${result.project.title}, con ocho asentamientos y dos ríos que llegan al mar`} />
        <figcaption>Mapa SVG del mundo. Fuente de investigación: {result.world.sources}.</figcaption>
      </figure>

      <div class="columns">
        <section aria-labelledby="factions-title">
          <h3 id="factions-title">Facciones</h3>
          {#each result.world.factions as faction (faction.id)}
            <article class="card">
              <h4>{faction.name} <small>{faction.type}</small></h4>
              <p><strong>Objetivo:</strong> {faction.goal}</p>
              <p><strong>Método:</strong> {faction.method}</p>
              <p><strong>Recurso:</strong> {faction.resource}</p>
              <p><strong>Grieta:</strong> {faction.rift}</p>
            </article>
          {/each}
        </section>
        <section aria-labelledby="cast-title">
          <h3 id="cast-title">Elenco</h3>
          {#each result.world.cast as character (character.id)}
            <article class="card">
              <h4>{character.name} <small>{character.archetype}</small></h4>
              <p><strong>Deseo:</strong> {character.desire} · <strong>Temor:</strong> {character.fear}</p>
              <p><strong>Secreto:</strong> {character.secret}</p>
              <ol>{#each character.agenda as step}<li>{step}</li>{/each}</ol>
            </article>
          {/each}
        </section>
      </div>

      <h3>Historia y agravios activos</h3>
      <ol class="history">
        {#each result.world.history as event (event.id)}
          <li><span class="year">Año {event.year}</span> {event.text}{#if event.active_grudge}<span class="deadline"> Agravio activo · plazo de {event.deadline_turns} turnos</span>{/if}</li>
        {/each}
      </ol>
      <p class="small">Proyecto {result.project.id}. La compilación quedó guardada en la biblioteca.</p>
    </section>
  {/if}
</section>

<style>
  section { max-width: 1000px; }
  form { display: grid; gap: 0.65rem; max-width: 700px; margin: 1.5rem 0 2rem; }
  label { font-weight: 650; }
  label span, .small, figcaption { color: var(--text-soft); font-size: 0.9rem; }
  textarea, input { color: var(--text); background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius-md); padding: 0.7rem 0.8rem; font: inherit; width: 100%; }
  textarea { resize: vertical; }
  button { min-height: 40px; width: fit-content; padding: 0.55rem 1rem; border: 1px solid var(--accent); border-radius: var(--radius-md); color: var(--accent-ink); background: var(--accent); font: inherit; font-weight: 700; cursor: pointer; }
  button:disabled { opacity: 0.65; cursor: progress; }
  button:focus-visible, input:focus-visible, textarea:focus-visible { outline: 3px solid var(--focus); outline-offset: 2px; }
  .seed-row, .heading-row { display: flex; align-items: center; gap: 0.75rem; }
  .secondary { color: var(--text); background: var(--surface); border-color: var(--line); white-space: nowrap; }
  .compiled { border-top: 1px solid var(--line); padding-top: 1.5rem; }
  .eyebrow { color: var(--accent); font-size: 0.78rem; letter-spacing: 0.06em; text-transform: uppercase; }
  .saved { margin-left: auto; color: var(--ok); border: 1px solid var(--line); border-radius: 999px; padding: 0.35rem 0.65rem; white-space: nowrap; }
  figure { margin: 1.5rem 0; padding: 0.75rem; background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius-md); }
  figure img { display: block; width: 100%; max-height: 460px; object-fit: contain; }
  figcaption { margin-top: 0.6rem; }
  .columns { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 1rem; }
  .card { margin: 0.65rem 0; padding: 0.8rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  .card h4, .card p { margin: 0 0 0.45rem; }
  small { color: var(--text-soft); font-weight: 400; }
  .history { padding-left: 1.4rem; }
  .history li { margin: 0.7rem 0; }
  .year { color: var(--accent); font-weight: 700; }
  .deadline { color: var(--warn); }
  .notice { padding: 0.75rem; border: 1px solid var(--bad); border-radius: var(--radius-md); }
  @media (max-width: 700px) { .columns { grid-template-columns: 1fr; } .seed-row, .heading-row { align-items: stretch; flex-direction: column; } .saved { margin-left: 0; width: fit-content; } }
</style>
