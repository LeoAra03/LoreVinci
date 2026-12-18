<script lang="ts">
  import { onMount } from "svelte";
  import { ipc, type Envelope } from "../lib/ipc";
  import { navigate } from "../lib/router.svelte";
  import { portraitFor } from "../lib/portraits";

  interface Fact { text: string; doubt: boolean; at: number }
  interface Character { id: string; name: string; role: string; alive: boolean; memories: string[]; traits: { register: string; tic: string; want: string; fear: string; secret: string; impulse: number }; agenda: { text: string; done: boolean }[]; emotion: string; trust: number; tension: number; onstage: boolean; last_line: string; beliefs: { text: string; doubt: boolean; at: number }[] }
  interface Run { id: string; title: string; mode: string; facts: Fact[]; world: { laws: string[]; places: string[]; cast: Character[]; events: { at: number; text: string }[] } }
  let run = $state<Run | null>(null);
  let selectedPersonId = $state("");
  let selectedPerson = $derived(run?.world.cast.find((person) => person.id === selectedPersonId) ?? null);
  let error = $state("");
  let busy = $state(false);

  async function load() {
    let id = "";
    try { id = localStorage.getItem("lorevinci.activeProject") ?? ""; } catch { /* mostrar estado vacío sin romper la vista */ }
    if (!id) { error = "Selecciona una obra en la Biblioteca para abrir su códex."; return; }
    busy = true;
    const response: Envelope<{ run: Run }> = await ipc("project.open", { id });
    if (response.ok) {
      run = response.data.run;
      selectedPersonId = response.data.run.world.cast.find((person) => person.alive)?.id ?? "";
    } else error = response.message;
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
    <div class="codex-heading"><div><p class="eyebrow">Obra abierta</p><h2>{run.title}</h2></div><span class="entry-count">{run.facts.length} hechos · {run.world.cast.length} personajes</span></div>
    <div class="codex-layout">
      <aside class="index-panel" aria-label="Índice del códex">
        <h3>Elenco</h3>
        {#if run.world.cast.length}
          <ul class="people-index">{#each run.world.cast.slice().sort((a, b) => a.name.localeCompare(b.name, "es")) as person (person.id)}
            <li><button type="button" class:active={selectedPersonId === person.id} aria-current={selectedPersonId === person.id ? "true" : undefined} onclick={() => selectedPersonId = person.id}><img src={portraitFor(person.name, `${run?.id}:${person.id}`)} alt="" /><span>{person.name}<small>{person.role}</small></span></button></li>
          {/each}</ul>
        {:else}<p>No hay personajes registrados.</p>{/if}
        <details><summary>Lugares ({run.world.places.length})</summary><ul>{#each run.world.places as place}<li>{place}</li>{/each}</ul></details>
        <details><summary>Hechos ({run.facts.length})</summary><ol>{#each run.facts.slice().reverse().slice(0, 20) as fact}<li class:doubt={fact.doubt}>{fact.text}<small>Turno {fact.at}{fact.doubt ? " · por confirmar" : " · canon"}</small></li>{/each}</ol></details>
      </aside>

      <article class="profile" aria-live="polite">
        {#if selectedPerson}
          <div class="profile-hero"><img src={portraitFor(selectedPerson.name, `${run.id}:${selectedPerson.id}`)} alt="" /><div><span class="eyebrow">{selectedPerson.onstage ? "En escena" : selectedPerson.alive ? "Vinculado al mundo" : "Fuera de escena"}</span><h3>{selectedPerson.name}</h3><p>{selectedPerson.role}</p></div></div>
          {#if selectedPerson.last_line}<blockquote>{selectedPerson.last_line}</blockquote>{/if}
          <section class="profile-section"><h4>Rasgos y motivación</h4><dl class="traits"><div><dt>Deseo</dt><dd>{selectedPerson.traits.want || "Sin registrar"}</dd></div><div><dt>Temor</dt><dd>{selectedPerson.traits.fear || "Sin registrar"}</dd></div><div><dt>Secreto</dt><dd>{selectedPerson.traits.secret || "Sin registrar"}</dd></div><div><dt>Registro</dt><dd>{selectedPerson.traits.register || "Sin registrar"}</dd></div><div><dt>Tic</dt><dd>{selectedPerson.traits.tic || "Sin registrar"}</dd></div></dl></section>
          <section class="profile-section"><h4>Agenda</h4>{#if selectedPerson.agenda.length}<ol class="agenda">{#each selectedPerson.agenda as step}<li class:done={step.done}><span>{step.text}</span><small>{step.done ? "Cumplido" : "Pendiente"}</small></li>{/each}</ol>{:else}<p>No hay pasos de agenda registrados.</p>{/if}</section>
          {#if selectedPerson.memories.length}<section class="profile-section"><h4>Memoria reciente</h4><ul class="memories">{#each selectedPerson.memories.slice(-4).reverse() as memory}<li>{memory}</li>{/each}</ul></section>{/if}
        {:else}
          <div class="empty-profile"><h3>Selecciona una entrada</h3><p>El índice reúne las personas y el canon de la obra.</p></div>
        {/if}
      </article>

      <aside class="canon-panel" aria-label="Canon y cronología">
        <section><h3>Leyes del mundo</h3>{#if run.world.laws.length}<ol>{#each run.world.laws as law}<li>{law}</li>{/each}</ol>{:else}<p>No hay leyes registradas.</p>{/if}</section>
        <section><h3>Vínculos</h3>{#if selectedPerson}<dl class="meters"><div><dt>Confianza</dt><dd><span>{selectedPerson.trust}</span><meter min="-100" max="100" value={selectedPerson.trust} aria-label={`Confianza ${selectedPerson.trust} de 100`}></meter></dd></div><div><dt>Tensión</dt><dd><span>{selectedPerson.tension}</span><meter min="0" max="100" value={selectedPerson.tension} aria-label={`Tensión ${selectedPerson.tension} de 100`}></meter></dd></div><div><dt>Estado emocional</dt><dd>{selectedPerson.emotion}</dd></div></dl>{:else}<p>Selecciona un personaje para consultar sus vínculos.</p>{/if}</section>
        <section><h3>Cronología</h3>{#if run.world.events.length}<ol class="timeline">{#each run.world.events.slice().reverse().slice(0, 8) as event}<li><strong>Año {event.at}</strong><span>{event.text}</span></li>{/each}</ol>{:else}<p>La cronología se completará al jugar.</p>{/if}</section>
      </aside>
    </div>
  {/if}
</section>

<style>
  section { width: min(100%, 1440px); }
  h1, h2, h3, h4 { font-family: var(--font-serif); }
  h1 { margin: 0; }
  h2 { margin: .2rem 0; }
  h3 { margin-top: 0; }
  .eyebrow { margin: 0 0 .25rem; color: var(--text-soft); font-size: .7rem; font-weight: 700; letter-spacing: .1em; text-transform: uppercase; }
  .lead { max-width: 70ch; color: var(--text-soft); }
  .heading, .codex-heading { display: flex; justify-content: space-between; align-items: center; gap: 1rem; }
  .codex-heading { margin: 1.5rem 0 .8rem; }
  .entry-count { color: var(--text-soft); font-size: .8rem; font-variant-numeric: tabular-nums; }
  button { min-height: 44px; padding: .55rem .75rem; border: 1px solid var(--line); border-radius: var(--radius-sm); color: var(--text); background: transparent; font: inherit; cursor: pointer; }
  button:hover { background: color-mix(in srgb, var(--surface) 70%, var(--bg-soft)); }
  .codex-layout { display: grid; grid-template-columns: minmax(190px, 240px) minmax(0, 1fr) minmax(220px, 285px); gap: .75rem; align-items: start; }
  .index-panel, .profile, .canon-panel { min-width: 0; padding: 1rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  .index-panel { max-height: 75vh; overflow-y: auto; }
  .index-panel h3, .canon-panel h3 { margin: 0 0 .6rem; font-size: 1rem; }
  .people-index { display: grid; gap: .25rem; margin: 0 0 1rem; padding: 0; list-style: none; }
  .people-index li { margin: 0; }
  .people-index button { display: flex; width: 100%; min-height: 48px; align-items: center; gap: .55rem; padding: .35rem; border-color: transparent; text-align: left; }
  .people-index button.active { border-color: var(--line); background: color-mix(in srgb, var(--accent) 8%, var(--surface)); box-shadow: inset 2px 0 var(--accent); }
  .people-index img { width: 34px; height: 34px; flex: none; border: 1px solid var(--line); border-radius: 50%; }
  .people-index button > span { min-width: 0; overflow-wrap: anywhere; font-size: .82rem; }
  .people-index small { display: block; overflow: hidden; color: var(--text-soft); font-size: .7rem; text-overflow: ellipsis; white-space: nowrap; }
  .index-panel details { padding: .55rem 0; border-top: 1px solid var(--line); }
  .index-panel summary { cursor: pointer; color: var(--text-soft); font-size: .82rem; }
  .index-panel details li { margin: .4rem 0; overflow-wrap: anywhere; font-size: .82rem; }
  .profile { min-height: 75vh; padding: clamp(1rem, 2.5vw, 1.8rem); background: #f7f2e8; color: #2c2430; border-color: #d7cdb8; }
  .profile-hero { display: flex; align-items: center; gap: 1rem; padding-bottom: 1rem; border-bottom: 1px solid #d7cdb8; }
  .profile-hero img { width: clamp(72px, 10vw, 104px); height: clamp(72px, 10vw, 104px); flex: none; border: 2px solid #a98eb6; border-radius: 50%; background: #efe6d7; }
  .profile-hero h3 { margin: .1rem 0; font-size: clamp(1.4rem, 2.5vw, 2rem); }
  .profile-hero p { margin: 0; color: #716678; }
  .profile .eyebrow { color: #716678; }
  blockquote { margin: 1rem 0; padding-left: .9rem; border-left: 2px solid var(--accent); color: #493b4d; font: italic 1.05rem/1.65 var(--font-serif); }
  .profile-section { margin-top: 1.2rem; }
  .profile-section h4 { margin: 0 0 .5rem; font-family: var(--font-sans); font-size: .82rem; }
  .traits { display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); gap: .5rem; margin: 0; }
  .traits div { min-width: 0; padding: .55rem; border: 1px solid #ded4c3; border-radius: var(--radius-sm); }
  .traits dt { color: #716678; font-size: .7rem; font-weight: 700; text-transform: uppercase; }
  .traits dd { margin: .15rem 0 0; overflow-wrap: anywhere; font: .9rem/1.45 var(--font-serif); }
  .agenda, .memories { display: grid; gap: .35rem; margin: 0; padding: 0; list-style: none; }
  .agenda li, .memories li { display: flex; justify-content: space-between; gap: .6rem; padding: .55rem; border-bottom: 1px solid #ded4c3; overflow-wrap: anywhere; }
  .agenda li.done { color: #637263; }
  .agenda small { flex: none; color: #716678; font-size: .68rem; }
  .memories li { display: block; font: .9rem/1.5 var(--font-serif); }
  .canon-panel { display: grid; gap: 1rem; }
  .canon-panel section + section { padding-top: .9rem; border-top: 1px solid var(--line); }
  .canon-panel li { margin: .5rem 0; overflow-wrap: anywhere; font-size: .8rem; }
  .canon-panel p { color: var(--text-soft); font-size: .82rem; }
  .meters { display: grid; gap: .6rem; margin: 0; }
  .meters dt { color: var(--text-soft); font-size: .72rem; }
  .meters dd { display: flex; align-items: center; gap: .5rem; margin: .15rem 0 0; font-variant-numeric: tabular-nums; font-size: .82rem; }
  .meters dd span { min-width: 2ch; }
  meter { flex: 1; width: 100%; height: .55rem; accent-color: var(--accent); }
  .timeline { display: grid; gap: .35rem; margin: 0; padding: 0; list-style: none; }
  .timeline li { display: grid; gap: .15rem; margin: 0; padding: .45rem 0; border-bottom: 1px solid var(--line); }
  .timeline strong { color: var(--text-soft); font-size: .72rem; font-variant-numeric: tabular-nums; }
  .timeline span { font-size: .78rem; overflow-wrap: anywhere; }
  li.doubt { color: var(--warn); }
  .empty-state, .empty-profile { max-width: 700px; padding: 1rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  @media(max-width: 1120px) { .codex-layout { grid-template-columns: minmax(170px,220px) minmax(0,1fr); } .canon-panel { grid-column: 1 / -1; grid-template-columns: repeat(3,minmax(0,1fr)); } .canon-panel section + section { padding: 0 0 0 .75rem; border-top: 0; border-left: 1px solid var(--line); } }
  @media(max-width: 700px) { .codex-layout { grid-template-columns: minmax(0,1fr); } .index-panel { max-height: 340px; } .canon-panel { grid-column: auto; grid-template-columns: minmax(0,1fr); } .canon-panel section + section { padding: .8rem 0 0; border-top: 1px solid var(--line); border-left: 0; } .heading { align-items: stretch; flex-direction: column; } }
  @media(max-width: 440px) { .traits { grid-template-columns: minmax(0,1fr); } .codex-heading { align-items: start; flex-direction: column; } }
</style>
