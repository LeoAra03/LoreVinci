<script lang="ts">
  import { onMount } from "svelte";
  import { ipc, type Envelope } from "../lib/ipc";
  import { navigate } from "../lib/router.svelte";

  interface Fact { text: string; doubt: boolean; at: number }
  interface Character { id: string; name: string; role: string; alive: boolean; memories: string[] }
  interface Run { title: string; mode: string; facts: Fact[]; world: { laws: string[]; places: string[]; cast: Character[]; events: { at: number; text: string }[] } }
  let run = $state<Run | null>(null);
  let error = $state("");
  let busy = $state(false);

  async function load() {
    let id = "";
    try { id = localStorage.getItem("lorevinci.activeProject") ?? ""; } catch { /* mostrar estado vacío sin romper la vista */ }
    if (!id) { error = "Selecciona una obra en la Biblioteca para abrir su códex."; return; }
    busy = true;
    const response: Envelope<{ run: Run }> = await ipc("project.open", { id });
    if (response.ok) run = response.data.run;
    else error = response.message;
    busy = false;
  }
  onMount(() => { void load(); });
</script>

<svelte:head><title>Códex · LoreVinci</title><meta name="description" content="Consulta hechos, leyes, lugares y personajes de la obra abierta." /></svelte:head>

<section aria-labelledby="codex-title">
  <p class="eyebrow">Archivo de canon</p>
  <div class="heading"><div><h1 id="codex-title">Códex</h1><p class="lead">Hechos, reglas y personas vinculadas a la obra abierta. Las dudas se conservan como tales, no se convierten en canon.</p></div>{#if run}<button type="button" onclick={() => navigate(run?.mode === "write" ? "studio" : "mundo-rol")}>Volver a la obra</button>{/if}</div>
  {#if error}<div class="empty-state" role="status"><p>{error}</p><button type="button" onclick={() => navigate("library")}>Abrir Biblioteca</button></div>{/if}
  {#if busy}<p role="status" aria-live="polite">Cargando el archivo local…</p>{/if}
  {#if run}
    <h2>{run.title}</h2>
    <div class="grid">
      <article><h3>Hechos registrados</h3>{#if run.facts.length}<ol>{#each run.facts.slice().reverse().slice(0, 40) as fact}<li class:doubt={fact.doubt}>{fact.text}<small>Turno {fact.at}{fact.doubt ? " · pendiente de confirmar" : " · canon"}</small></li>{/each}</ol>{:else}<p>Aún no hay hechos registrados.</p>{/if}</article>
      <article><h3>Leyes</h3>{#if run.world.laws.length}<ul>{#each run.world.laws as law}<li>{law}</li>{/each}</ul>{:else}<p>No hay leyes en esta obra.</p>{/if}</article>
      <article><h3>Lugares</h3>{#if run.world.places.length}<ul>{#each run.world.places as place}<li>{place}</li>{/each}</ul>{:else}<p>No hay lugares registrados.</p>{/if}</article>
      <article><h3>Personajes</h3>{#if run.world.cast.length}<ul>{#each run.world.cast.filter((person) => person.alive) as person (person.id)}<li><strong>{person.name}</strong><span>{person.role}</span>{#if person.memories.length}<small>{person.memories.at(-1)}</small>{/if}</li>{/each}</ul>{:else}<p>No hay personajes registrados.</p>{/if}</article>
      <article class="wide"><h3>Cronología</h3>{#if run.world.events.length}<ol>{#each run.world.events.slice().reverse().slice(0, 30) as event}<li><strong>Año {event.at}</strong><span>{event.text}</span></li>{/each}</ol>{:else}<p>La cronología se completará a medida que avances.</p>{/if}</article>
    </div>
  {/if}
</section>

<style>
  section { width: min(100%, 1080px); }
  h1, h2, h3 { font-family: var(--font-serif); }
  h1 { margin: 0; }
  h2 { margin: 1.5rem 0 0.75rem; }
  h3 { margin-top: 0; }
  .eyebrow { color: var(--accent); font-size: 0.78rem; font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; }
  .lead { max-width: 70ch; color: var(--text-soft); }
  .heading { display: flex; justify-content: space-between; align-items: center; gap: 1rem; }
  button { min-height: 44px; padding: 0.6rem 0.85rem; border: 1px solid var(--line); border-radius: var(--radius-sm); color: var(--text); background: var(--surface); font: inherit; cursor: pointer; }
  .grid { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 0.75rem; }
  article, .empty-state { min-width: 0; padding: 1rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  .wide { grid-column: 1 / -1; }
  li { margin: 0.45rem 0; overflow-wrap: anywhere; }
  li small, li span { display: block; color: var(--text-soft); font-size: 0.85rem; }
  li.doubt { color: var(--warn); }
  .empty-state { max-width: 700px; }
  @media(max-width: 650px) { .grid { grid-template-columns: minmax(0, 1fr); } .wide { grid-column: auto; } .heading { align-items: stretch; flex-direction: column; } }
</style>
