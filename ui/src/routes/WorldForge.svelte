<script lang="ts">
  import { ipc, type Envelope, type ProjectSummary } from "../lib/ipc";

  interface DraftItem { id: string; name?: string; text?: string; pinned: boolean; [key: string]: unknown }
  interface CharacterDraft extends DraftItem { archetype: string; faction_id: string; desire: string; fear: string; secret: string; agenda: string[] }
  interface FactionDraft extends DraftItem { type: string; goal: string; method: string; resource: string; rift: string }
  interface HistoryDraft extends DraftItem { year: number; active_grudge: boolean; deadline_turns: number | null }
  interface WorldDraft {
    draft_id: string; title: string; premise: string; genre: string; epoch: string; domains: string[];
    places: DraftItem[]; cast: CharacterDraft[]; factions: FactionDraft[];
    laws: DraftItem[]; history: HistoryDraft[]; map_svg: string;
  }
  interface SealResult { project: ProjectSummary; seal_hash: string }

  let topic = $state("");
  let title = $state("");
  let seed = $state(crypto.randomUUID());
  let busy = $state(false);
  let error = $state("");
  let draft = $state<WorldDraft | null>(null);
  let sealed = $state<SealResult | null>(null);
  let confirmDiscard = $state(false);
  let edits = $state<Record<string, string>>({});
  let mapUrl = $derived(draft ? `data:image/svg+xml;charset=utf-8,${encodeURIComponent(draft.map_svg)}` : "");

  async function createDraft() {
    if (!topic.trim() || busy) return;
    busy = true; error = ""; sealed = null; draft = null; confirmDiscard = false; edits = {};
    const response: Envelope<WorldDraft> = await ipc("world.draft.create", {
      topic: topic.trim(), title: title.trim() || undefined, seed,
    });
    if (response.ok) draft = response.data;
    else error = response.message;
    busy = false;
  }

  async function mutateDraft(command: string, args: Record<string, unknown>) {
    if (!draft || busy) return;
    busy = true; error = "";
    const response: Envelope<WorldDraft> = await ipc(command, { draftId: draft.draft_id, ...args });
    if (response.ok) draft = response.data;
    else error = response.message;
    busy = false;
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
    await mutateDraft("world.draft.edit", { section, itemId: item.id, value: editValue(item) });
    delete edits[item.id];
  }

  async function sealWorld() {
    if (!draft || busy) return;
    busy = true; error = "";
    const response: Envelope<SealResult> = await ipc("world.seal", { draftId: draft.draft_id, player: "Tú" });
    if (response.ok) sealed = response.data;
    else error = response.message;
    busy = false;
  }

  async function closeDraft() {
    if (!draft || busy) return;
    if (!confirmDiscard) { confirmDiscard = true; return; }
    busy = true; error = "";
    const response = await ipc("world.draft.close", { draftId: draft.draft_id });
    if (response.ok) { draft = null; confirmDiscard = false; edits = {}; }
    else error = response.message;
    busy = false;
  }
</script>

<svelte:head>
  <title>Forja de mundos · LoreVinci</title>
</svelte:head>

<section aria-labelledby="ruta-title">
  <h1 id="ruta-title">Forja de mundos</h1>
  <p class="prose">Escribe una idea y el compilador local propondrá geografía, historia, facciones y elenco. Fija, rerolla, edita o descarta cada pieza antes de sellar el canon. No se necesita conexión.</p>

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
    <button type="submit" disabled={busy || !topic.trim()}>{busy ? "Preparando borrador…" : "Preparar borrador"}</button>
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
        {#if sealed}<span class="saved">Guardado en biblioteca: {sealed.project.id}</span>{/if}
      </div>

      <figure>
        <img src={mapUrl} alt={`Mapa SVG de ${draft.title}, con asentamientos y ríos que alcanzan el mar`} />
        <figcaption>{draft.premise}</figcaption>
      </figure>

      <div class="phase-heading">
        <div><h3>Fase de revisión</h3><p>Las piezas fijadas no cambian al rerollear. Los descartes respetan los mínimos del mundo.</p></div>
        <div class="phase-actions">
          {#if !sealed}<button type="button" class="secondary" onclick={closeDraft} disabled={busy}>{confirmDiscard ? "Confirmar descarte" : "Descartar borrador"}</button>{/if}
          <button type="button" onclick={sealWorld} disabled={busy || !!sealed}>{busy ? "Sellando…" : sealed ? "Mundo sellado" : "Sellar mundo y guardar"}</button>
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
  button { min-height: 36px; padding: 0.45rem 0.8rem; border: 1px solid var(--accent); border-radius: var(--radius-md); color: var(--accent-ink); background: var(--accent); font: inherit; font-weight: 650; cursor: pointer; }
  button:disabled { opacity: 0.55; cursor: not-allowed; }
  button:focus-visible, input:focus-visible, textarea:focus-visible { outline: 3px solid var(--focus); outline-offset: 2px; }
  .seed-row, .heading-row, .phase-heading { display: flex; align-items: center; gap: 0.75rem; }
  .secondary { color: var(--text); background: var(--surface); border-color: var(--line); white-space: nowrap; }
  .compiled { border-top: 1px solid var(--line); padding-top: 1.5rem; }
  .eyebrow { color: var(--accent); font-size: 0.78rem; letter-spacing: 0.06em; text-transform: uppercase; }
  .saved { margin-left: auto; color: var(--ok); border: 1px solid var(--line); border-radius: 999px; padding: 0.35rem 0.65rem; white-space: nowrap; }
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
  @media (max-width: 700px) { .seed-row, .heading-row, .phase-heading { align-items: stretch; flex-direction: column; } .saved { margin-left: 0; width: fit-content; } }
</style>
