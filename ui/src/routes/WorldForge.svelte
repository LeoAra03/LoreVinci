<script lang="ts">
  import { onMount } from "svelte";
  import { ipc, type Envelope, type ProjectSummary } from "../lib/ipc";
  import { navigate } from "../lib/router.svelte";

  interface DraftItem { id: string; name?: string; text?: string; pinned: boolean; [key: string]: unknown }
  interface CharacterDraft extends DraftItem { archetype: string; faction_id: string; desire: string; fear: string; secret: string; agenda: string[] }
  interface FactionDraft extends DraftItem { type: string; goal: string; method: string; resource: string; rift: string }
  interface HistoryDraft extends DraftItem { year: number; active_grudge: boolean; deadline_turns: number | null }
  interface WorldDraft {
    draft_id: string; seed: string; title: string; premise: string; genre: string; epoch: string; domains: string[];
    places: DraftItem[]; cast: CharacterDraft[]; factions: FactionDraft[];
    laws: DraftItem[]; history: HistoryDraft[]; map_svg: string;
  }
  interface SealResult { project: ProjectSummary; seal_hash: string; warning?: string | null }
  interface WorldDraftList { drafts: WorldDraft[]; warning?: string | null }

  let topic = $state("");
  let title = $state("");
  let seed = $state<string>(crypto.randomUUID());
  let busy = $state(false);
  let error = $state("");
  let draft = $state<WorldDraft | null>(null);
  let sealed = $state<SealResult | null>(null);
  let confirmDiscard = $state(false);
  let edits = $state<Record<string, string>>({});
  let savedDrafts = $state<WorldDraft[]>([]);
  let restoreWarning = $state("");
  const stages = ["Tópico", "Clasificación", "Geografía", "Historia", "Facciones", "Elenco", "Sellado"];
  let pipelineStage = $derived(sealed ? 8 : draft ? 7 : 1);
  let mapUrl = $derived(draft ? `data:image/svg+xml;charset=utf-8,${encodeURIComponent(draft.map_svg)}` : "");

  function rememberDraft(value: WorldDraft) {
    savedDrafts = [value, ...savedDrafts.filter((entry) => entry.draft_id !== value.draft_id)];
  }

  async function loadSavedDrafts() {
    const response: Envelope<WorldDraftList> = await ipc("world.draft.list");
    if (!response.ok) { restoreWarning = response.message; return; }
    savedDrafts = response.data.drafts;
    restoreWarning = response.data.warning ?? "";
  }

  function resumeDraft(value: WorldDraft) {
    if (Object.keys(edits).length) {
      error = "Guarda o descarta primero las ediciones que aún no aplicaste.";
      return;
    }
    draft = value;
    seed = value.seed;
    topic = value.premise;
    title = value.title;
    sealed = null;
    error = "";
    confirmDiscard = false;
  }

  onMount(() => { void loadSavedDrafts(); });

  async function createDraft() {
    if (!topic.trim() || busy) return;
    if (Object.keys(edits).length) {
      error = "Aplica o descarta las ediciones pendientes antes de crear otro borrador.";
      return;
    }
    busy = true; error = "";
    const response: Envelope<WorldDraft> = await ipc("world.draft.create", {
      topic: topic.trim(), title: title.trim() || undefined, seed,
    });
    if (response.ok) {
      draft = response.data;
      rememberDraft(response.data);
      sealed = null; confirmDiscard = false; edits = {};
    } else error = response.message;
    busy = false;
  }

  async function mutateDraft(command: string, args: Record<string, unknown>): Promise<boolean> {
    if (!draft || busy) return false;
    busy = true; error = "";
    const response: Envelope<WorldDraft> = await ipc(command, { draftId: draft.draft_id, ...args });
    if (response.ok) { draft = response.data; rememberDraft(response.data); }
    else error = response.message;
    busy = false;
    return response.ok;
  }

  function reroll(section: string, item: DraftItem) {
    return mutateDraft("world.draft.reroll", { section, itemId: item.id });
  }
  function togglePin(section: string, item: DraftItem) {
    return mutateDraft("world.draft.pin", { section, itemId: item.id, pinned: !item.pinned });
  }
  function discard(section: string, item: DraftItem) {
    return mutateDraft("world.draft.discard", { section, itemId: item.id });
  }
  function editValue(item: DraftItem) { return edits[item.id] ?? item.name ?? item.text ?? ""; }
  async function saveEdit(section: string, item: DraftItem) {
    if (await mutateDraft("world.draft.edit", { section, itemId: item.id, value: editValue(item) })) {
      delete edits[item.id];
    }
  }

  async function sealWorld() {
    if (!draft || busy) return;
    busy = true; error = "";
    const response: Envelope<SealResult> = await ipc("world.seal", { draftId: draft.draft_id, player: "Tú" });
    if (response.ok) {
      sealed = response.data;
      confirmDiscard = false;
      savedDrafts = savedDrafts.filter((entry) => entry.draft_id !== draft?.draft_id);
      try { localStorage.setItem("lorevinci.activeProject", response.data.project.id); } catch { /* La obra puede abrirse desde la Biblioteca. */ }
      if (response.data.warning) error = response.data.warning;
    } else error = response.message;
    busy = false;
  }

  async function closeDraft() {
    if (!draft || busy) return;
    if (!confirmDiscard) { confirmDiscard = true; return; }
    busy = true; error = "";
    const response = await ipc("world.draft.close", { draftId: draft.draft_id });
    if (response.ok) {
      const closedId = draft.draft_id;
      draft = null; confirmDiscard = false; edits = {};
      savedDrafts = savedDrafts.filter((entry) => entry.draft_id !== closedId);
    } else error = response.message;
    busy = false;
  }
</script>

<svelte:head>
  <title>Forja de mundos · LoreVinci</title>
</svelte:head>

<section aria-labelledby="ruta-title">
  <h1 id="ruta-title">Forja de mundos</h1>
  <p class="prose">Escribe una idea y el compilador local propondrá geografía, historia, facciones y elenco. Fija, vuelve a generar, edita o descarta cada pieza antes de sellar el canon. No se necesita conexión.</p>

  <ol class="pipeline" aria-label="Etapas de creación del mundo">
    {#each stages as stage, index}
      <li class:complete={pipelineStage > index + 1} class:current={pipelineStage === index + 1} aria-current={pipelineStage === index + 1 ? "step" : undefined}>
        <span>{index + 1}</span><strong>{stage}</strong>
      </li>
    {/each}
  </ol>

  {#if restoreWarning}<p class="notice warning" role="status">{restoreWarning}</p>{/if}
  {#if savedDrafts.length}
    <section class="saved-drafts" aria-labelledby="saved-drafts-title">
      <div class="saved-heading"><div><h2 id="saved-drafts-title">Borradores guardados</h2><p>Se conservan localmente y puedes retomarlos después de cerrar la aplicación.</p></div></div>
      <ul>
        {#each savedDrafts as saved (saved.draft_id)}
          <li>
            <div><strong>{saved.title}</strong><span>Semilla {saved.seed} · {saved.genre} · {saved.epoch}</span></div>
            <button type="button" class="secondary" onclick={() => resumeDraft(saved)}>Abrir borrador</button>
          </li>
        {/each}
      </ul>
    </section>
  {/if}

  <form onsubmit={(event) => { event.preventDefault(); void createDraft(); }}>
    <label for="world-topic">Tópico</label>
    <textarea id="world-topic" bind:value={topic} rows="3" maxlength="240" placeholder="Una ciudad medieval junto a un río que recuerda los nombres" required></textarea>
    <label for="world-title">Título <span>(opcional)</span></label>
    <input id="world-title" bind:value={title} maxlength="100" placeholder="Se usa el tópico como título" />
    <label for="world-seed">Semilla determinista</label>
    <div class="seed-row">
      <input id="world-seed" bind:value={seed} required />
      <button type="button" class="secondary" onclick={() => seed = crypto.randomUUID()}>Nueva semilla</button>
    </div>
    <button type="submit" class:primary={!draft} disabled={busy || !topic.trim()}>{busy ? "Preparando borrador…" : "Preparar borrador"}</button>
  </form>

  {#if error}<p class="notice error" role="alert">{error}</p>{/if}

  {#if draft}
    <section class="compiled" aria-live="polite" aria-labelledby="compiled-title">
      <div class="heading-row">
        <div>
          <p class="eyebrow">Borrador sin sellar · semilla {seed}</p>
          <h2 id="compiled-title">{draft.title}</h2>
          <p>{draft.genre} · {draft.epoch} · {draft.domains.join(", ") || "sin dominios elementales"}</p>
        </div>
        {#if sealed}<div class="seal-actions"><span class="saved">Guardado en la Biblioteca</span><button type="button" class="secondary" onclick={() => navigate("mundo-rol")}>Abrir mundo</button></div>{/if}
      </div>

      <figure>
        <img src={mapUrl} alt={`Mapa SVG de ${draft.title}, con asentamientos y ríos que alcanzan el mar`} />
        <figcaption>{draft.premise}</figcaption>
      </figure>

      <div class="phase-heading">
        <div><h3>Fase de revisión</h3><p>Las piezas fijadas no cambian al rerollear. Los descartes respetan los mínimos del mundo.</p></div>
        <div class="phase-actions">
          {#if !sealed || error}
            <button type="button" class="secondary" onclick={closeDraft} disabled={busy}>{confirmDiscard ? "Confirmar cierre" : sealed ? "Retirar borrador conservado" : "Descartar borrador"}</button>
            {#if confirmDiscard}<button type="button" class="secondary" onclick={() => confirmDiscard = false} disabled={busy}>Cancelar</button>{/if}
          {/if}
          <button type="button" class:primary={!sealed} onclick={sealWorld} disabled={busy || !!sealed}>{busy ? "Sellando…" : sealed ? "Mundo sellado" : "Sellar mundo y guardar"}</button>
        </div>
      </div>

      <h3>Geografía</h3>
      <div class="card-list">
        {#each draft.places as item (item.id)}
          <article class="item-card">
            <div class="item-main"><strong>{item.name}</strong><span>{item.kind} · {item.biome} · recurso: {item.resource}</span></div>
            <input aria-label={`Editar ${item.name}`} value={editValue(item)} oninput={(e) => edits[item.id] = e.currentTarget.value} />
            <div class="actions"><button type="button" onclick={() => saveEdit("places", item)} disabled={busy}>Guardar edición</button><button type="button" onclick={() => togglePin("places", item)} disabled={busy}>{item.pinned ? "Desfijar" : "Fijar"}</button><button type="button" onclick={() => reroll("places", item)} disabled={busy || item.pinned}>Rerollar</button><button type="button" class="danger" onclick={() => discard("places", item)} disabled={busy || item.pinned}>Descartar</button></div>
          </article>
        {/each}
      </div>

      <h3>Facciones</h3>
      <div class="card-list">
        {#each draft.factions as item (item.id)}
          <article class="item-card">
            <div class="item-main"><strong>{item.name} <small>{item.type}</small></strong><span>Objetivo: {item.goal} · Recurso: {item.resource}</span><span>Grieta: {item.rift}</span></div>
            <input aria-label={`Editar ${item.name}`} value={editValue(item)} oninput={(e) => edits[item.id] = e.currentTarget.value} />
            <div class="actions"><button type="button" onclick={() => saveEdit("factions", item)} disabled={busy}>Guardar edición</button><button type="button" onclick={() => togglePin("factions", item)} disabled={busy}>{item.pinned ? "Desfijar" : "Fijar"}</button><button type="button" onclick={() => reroll("factions", item)} disabled={busy || item.pinned}>Rerollar</button><button type="button" class="danger" onclick={() => discard("factions", item)} disabled={busy || item.pinned}>Descartar</button></div>
          </article>
        {/each}
      </div>

      <h3>Elenco y agendas</h3>
      <div class="card-list">
        {#each draft.cast as item (item.id)}
          <article class="item-card">
            <div class="item-main"><strong>{item.name} <small>{item.archetype}</small></strong><span>Deseo: {item.desire} · Temor: {item.fear}</span><span>Agenda: {item.agenda.join(" → ")}</span></div>
            <input aria-label={`Editar ${item.name}`} value={editValue(item)} oninput={(e) => edits[item.id] = e.currentTarget.value} />
            <div class="actions"><button type="button" onclick={() => saveEdit("cast", item)} disabled={busy}>Guardar edición</button><button type="button" onclick={() => togglePin("cast", item)} disabled={busy}>{item.pinned ? "Desfijar" : "Fijar"}</button><button type="button" onclick={() => reroll("cast", item)} disabled={busy || item.pinned}>Rerollar</button><button type="button" class="danger" onclick={() => discard("cast", item)} disabled={busy || item.pinned}>Descartar</button></div>
          </article>
        {/each}
      </div>

      <h3>Leyes y canon inicial</h3>
      <div class="card-list">
        {#each draft.laws as item (item.id)}
          <article class="item-card">
            <div class="item-main"><strong>{item.text}</strong></div>
            <input aria-label="Editar ley" value={editValue(item)} oninput={(e) => edits[item.id] = e.currentTarget.value} />
            <div class="actions"><button type="button" onclick={() => saveEdit("laws", item)} disabled={busy}>Guardar edición</button><button type="button" onclick={() => togglePin("laws", item)} disabled={busy}>{item.pinned ? "Desfijar" : "Fijar"}</button><button type="button" onclick={() => reroll("laws", item)} disabled={busy || item.pinned}>Rerollar</button><button type="button" class="danger" onclick={() => discard("laws", item)} disabled={busy || item.pinned}>Descartar</button></div>
          </article>
        {/each}
      </div>

      <h3>Historia y agravios activos</h3>
      <div class="card-list">
        {#each draft.history as item (item.id)}
          <article class="item-card">
            <div class="item-main"><strong>Año {item.year} · {item.text}</strong>{#if item.active_grudge}<span class="deadline">Agravio activo · plazo: {item.deadline_turns} turnos</span>{/if}</div>
            <input aria-label={`Editar hito del año ${item.year}`} value={editValue(item)} oninput={(e) => edits[item.id] = e.currentTarget.value} />
            <div class="actions"><button type="button" onclick={() => saveEdit("history", item)} disabled={busy}>Guardar edición</button><button type="button" onclick={() => togglePin("history", item)} disabled={busy}>{item.pinned ? "Desfijar" : "Fijar"}</button><button type="button" onclick={() => reroll("history", item)} disabled={busy || item.pinned}>Rerollar</button><button type="button" class="danger" onclick={() => discard("history", item)} disabled={busy || item.pinned}>Descartar</button></div>
          </article>
        {/each}
      </div>
    </section>
  {/if}
</section>

<style>
  section { max-width: 1000px; }
  form { display: grid; gap: 0.65rem; max-width: 700px; margin: 1.5rem 0 2rem; }
  label { font-weight: 650; }
  label span, figcaption, .phase-heading p { color: var(--text-soft); font-size: 0.9rem; }
  textarea, input { color: var(--text); background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius-md); padding: 0.7rem 0.8rem; font: inherit; width: 100%; }
  textarea { resize: vertical; }
  button { min-height: 40px; padding: 0.45rem 0.8rem; border: 1px solid var(--line); border-radius: var(--radius-md); color: var(--text); background: var(--surface); font: inherit; font-weight: 600; cursor: pointer; }
  button.primary { border-color: var(--accent); color: var(--accent-ink); background: var(--accent); font-weight: 700; }
  button:disabled { opacity: 0.55; cursor: not-allowed; }
  button:focus-visible, input:focus-visible, textarea:focus-visible { outline: 3px solid var(--focus); outline-offset: 2px; }
  .seed-row, .heading-row, .phase-heading { display: flex; align-items: center; gap: 0.75rem; }
  .secondary { color: var(--text); background: var(--surface); border-color: var(--line); white-space: nowrap; }
  .pipeline { display: grid; grid-template-columns: repeat(7, minmax(88px, 1fr)); gap: 0.45rem; margin: 1.5rem 0; padding: 0 0 0.4rem; list-style: none; overflow-x: auto; }
  .pipeline li { display: grid; justify-items: start; gap: 0.35rem; padding: 0.55rem; border-top: 2px solid var(--line); color: var(--text-soft); font-size: 0.8rem; }
  .pipeline li > span { display: grid; place-items: center; width: 1.65rem; height: 1.65rem; border: 1px solid currentColor; border-radius: 50%; font-variant-numeric: tabular-nums; }
  .pipeline li.complete { color: var(--ok); border-color: var(--ok); }
  .pipeline li.current { color: var(--accent); border-color: var(--accent); }
  .pipeline li strong { font-size: 0.85rem; font-weight: 600; white-space: nowrap; }
  .saved-drafts { margin: 1.5rem 0; padding: 1rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  .saved-drafts h2 { margin: 0; font-size: 1.2rem; }
  .saved-drafts p { margin: 0.25rem 0 0.75rem; color: var(--text-soft); font-size: 0.9rem; }
  .saved-drafts ul { display: grid; gap: 0.5rem; margin: 0; padding: 0; list-style: none; }
  .saved-drafts li { display: flex; justify-content: space-between; align-items: center; gap: 1rem; padding: 0.65rem; border: 1px solid var(--line); border-radius: var(--radius-sm); }
  .saved-drafts li > div { display: grid; min-width: 0; }
  .saved-drafts li span { color: var(--text-soft); font-size: 0.85rem; overflow-wrap: anywhere; }
  .notice.warning { border-color: var(--warn); color: var(--text); }
  .compiled { border-top: 1px solid var(--line); padding-top: 1.5rem; }
  .eyebrow { color: var(--text-soft); font-size: 0.72rem; font-weight: 700; letter-spacing: 0.1em; text-transform: uppercase; }
  .seal-actions { display: flex; align-items: center; gap: 0.5rem; margin-left: auto; }
  .saved { color: var(--ok); border: 1px solid var(--line); border-radius: 999px; padding: 0.35rem 0.65rem; white-space: nowrap; }
  figure { margin: 1.5rem 0; padding: 0.75rem; background: var(--surface); border: 1px solid var(--line); border-radius: var(--radius-md); }
  figure img { display: block; width: 100%; max-height: 460px; object-fit: contain; }
  figcaption { margin-top: 0.6rem; }
  .phase-heading { justify-content: space-between; margin: 1.5rem 0; }
  .phase-actions { display: flex; gap: 0.5rem; flex-wrap: wrap; }
  .phase-heading h3, .phase-heading p { margin-bottom: 0.25rem; }
  .card-list { display: grid; gap: 0.65rem; margin-bottom: 1.5rem; }
  .item-card { display: grid; gap: 0.6rem; padding: 0.8rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  .item-main { display: grid; gap: 0.3rem; }
  .item-main span, small { color: var(--text-soft); font-size: 0.9rem; font-weight: 400; }
  .actions { display: flex; flex-wrap: wrap; gap: 0.4rem; }
  .actions button { color: var(--text); background: transparent; border-color: var(--line); }
  .actions .danger { color: var(--bad); }
  .deadline { color: var(--warn) !important; }
  .notice { padding: 0.75rem; border: 1px solid var(--bad); border-radius: var(--radius-md); }
  @media (max-width: 700px) {
    .seed-row, .heading-row, .phase-heading { align-items: stretch; flex-direction: column; }
    .seal-actions { align-items: stretch; flex-direction: column; margin-left: 0; }
    .saved { width: fit-content; max-width: 100%; overflow-wrap: anywhere; white-space: normal; }
    .saved-drafts li { align-items: stretch; flex-direction: column; }
    .saved-drafts li button { width: 100%; }
    .pipeline { grid-template-columns: repeat(7, minmax(76px, 1fr)); }
    .actions button { flex: 1 1 8rem; }
  }
</style>
