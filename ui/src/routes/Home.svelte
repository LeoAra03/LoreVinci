<script lang="ts">
  import { navigate } from "../lib/router.svelte";
</script>

<svelte:head><title>Inicio · LoreVinci</title><meta name="description" content="Escritura y mundos de rol en un espacio creativo local y privado." /></svelte:head>

<section aria-labelledby="home-title">
  <p class="eyebrow">Taller narrativo local</p>
  <h1 id="home-title">LoreVinci</h1>
  <p class="lead">Escribe, construye mundos y juega sin cuentas ni servicios de generación remotos. Tus obras permanecen en este equipo.</p>

  <div class="actions" aria-label="Accesos principales">
    <button type="button" class="primary" onclick={() => navigate("library")}>Abrir Biblioteca</button>
    <button type="button" onclick={() => navigate("world-forge")}>Crear un mundo</button>
    <button type="button" onclick={() => navigate("studio")}>Ir a Estudio</button>
  </div>

  <div class="feature-grid">
    <article><p class="eyebrow">01 · Escritura</p><h2>Estudio</h2><p>Trabaja por capítulos, conserva revisiones y exporta el manuscrito en formatos abiertos.</p><button type="button" onclick={() => navigate("studio")}>Abrir Estudio</button></article>
    <article><p class="eyebrow">02 · Worldbuilding</p><h2>Forja de mundos</h2><p>Parte de una semilla reproducible. Edita, fija y revisa cada pieza antes de sellar el canon.</p><button type="button" onclick={() => navigate("world-forge")}>Abrir Forja</button></article>
    <article><p class="eyebrow">03 · Privacidad</p><h2>Todo queda aquí</h2><p>El motor es determinista y offline. Solo los archivos que exportes salen del almacén local.</p><button type="button" onclick={() => navigate("status")}>Revisar estado local</button></article>
  </div>
</section>

<style>
  section { width: min(100%, 1080px); }
  h1, h2 { font-family: var(--font-serif); }
  h1 { margin: 0.2rem 0; font-size: clamp(2.2rem, 6vw, 4rem); }
  .eyebrow { color: var(--accent); font-size: 0.78rem; font-weight: 700; letter-spacing: 0.08em; text-transform: uppercase; }
  .lead { max-width: 65ch; color: var(--text-soft); font-size: clamp(1.05rem, 2vw, 1.25rem); }
  button { min-height: 44px; padding: 0.65rem 0.9rem; border: 1px solid var(--line); border-radius: var(--radius-sm); color: var(--text); background: var(--surface); font: inherit; font-weight: 650; cursor: pointer; }
  button.primary { color: var(--accent-ink); background: var(--accent); border-color: var(--accent); }
  .actions { display: flex; flex-wrap: wrap; gap: 0.6rem; margin: 1.5rem 0 2rem; }
  .feature-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 260px), 1fr)); gap: 0.8rem; }
  article { padding: 1.2rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  article h2 { margin: 0.3rem 0; }
  article p:not(.eyebrow) { min-height: 4.5em; color: var(--text-soft); }
</style>
