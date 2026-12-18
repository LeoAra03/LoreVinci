<script lang="ts">
  import { navigate } from "../lib/router.svelte";
</script>

<svelte:head>
  <title>Inicio · LoreVinci</title>
  <meta name="description" content="Escritura y mundos de rol en un espacio creativo local y privado." />
</svelte:head>

<section aria-labelledby="home-title">
  <div class="hero">
    <div class="hero-copy">
      <p class="eyebrow">Taller narrativo local <span>·</span> Desde el primer borrador</p>
      <h1 id="home-title">Toda historia<br />empieza <em>en algún lugar.</em></h1>
      <p class="lead">Escribe, construye mundos y juega sin cuentas ni servicios de generación remotos. Tus obras permanecen en este equipo.</p>
      <div class="actions" aria-label="Accesos principales">
        <button type="button" class="primary" onclick={() => navigate("library")}>Abrir Biblioteca</button>
        <button type="button" onclick={() => navigate("world-forge")}>Crear un mundo</button>
      </div>
    </div>
    <aside class="opening-note" aria-label="Una nota sobre LoreVinci">
      <div class="orbit" aria-hidden="true"><span></span><i></i></div>
      <p class="note-label">El principio de todo</p>
      <blockquote>«Las historias también necesitan un sitio al que volver.»</blockquote>
      <span class="note-rule" aria-hidden="true"></span>
      <p class="note-caption">Un taller privado para imaginar, escribir y jugar.</p>
    </aside>
  </div>

  <div class="section-heading">
    <div><p class="eyebrow">Tres caminos, un mismo taller</p><h2>¿Por dónde seguimos?</h2></div>
    <button type="button" class="text-link" onclick={() => navigate("status")}>Ver estado local <span aria-hidden="true">↗</span></button>
  </div>

  <div class="feature-grid">
    <article>
      <span class="index">01</span>
      <p class="eyebrow">Escritura</p>
      <h3>Estudio</h3>
      <p>Trabaja por capítulos, conserva revisiones y exporta el manuscrito en formatos abiertos.</p>
      <button type="button" class="card-link" onclick={() => navigate("studio")}>Abrir Estudio <span aria-hidden="true">→</span></button>
    </article>
    <article>
      <span class="index">02</span>
      <p class="eyebrow">Worldbuilding</p>
      <h3>Forja de mundos</h3>
      <p>Parte de una semilla reproducible. Edita, fija y revisa cada pieza antes de sellar el canon.</p>
      <button type="button" class="card-link" onclick={() => navigate("world-forge")}>Abrir Forja <span aria-hidden="true">→</span></button>
    </article>
    <article>
      <span class="index">03</span>
      <p class="eyebrow">Privacidad</p>
      <h3>Todo queda aquí</h3>
      <p>El motor es determinista y offline. Solo los archivos que exportes salen del almacén local.</p>
      <button type="button" class="card-link" onclick={() => navigate("status")}>Revisar estado local <span aria-hidden="true">→</span></button>
    </article>
  </div>
</section>

<style>
  section { width: min(100%, 1320px); margin-inline: auto; }
  h1, h2, h3, blockquote { font-family: var(--font-serif); }
  h1 { max-width: 13ch; margin: .5rem 0 1rem; font-size: clamp(2.5rem, 6vw, 5.2rem); font-weight: 500; line-height: 1.02; letter-spacing: -.035em; }
  h1 em { color: var(--text-soft); font-weight: 400; }
  .eyebrow { margin: 0 0 .5rem; color: var(--text-soft); font-size: .72rem; font-weight: 700; letter-spacing: .11em; text-transform: uppercase; }
  .hero-copy > .eyebrow span { padding-inline: .35rem; color: var(--line); }
  .lead { max-width: 58ch; color: var(--text-soft); font-size: clamp(1rem, 1.5vw, 1.15rem); }
  button { min-height: 44px; padding: .65rem .9rem; border: 1px solid var(--line); border-radius: var(--radius-sm); color: var(--text); background: var(--surface); font: inherit; font-weight: 600; cursor: pointer; }
  button:hover { border-color: var(--text-soft); }
  button.primary { color: var(--accent-ink); background: var(--accent); border-color: var(--accent); font-weight: 700; }
  button.primary:hover { background: #ffd166; border-color: #ffd166; }
  .hero { display: grid; grid-template-columns: minmax(0, 1.45fr) minmax(250px, .7fr); align-items: center; gap: clamp(2rem, 7vw, 7rem); min-height: min(58vh, 540px); padding: clamp(1.2rem, 4vw, 3.5rem) 0 clamp(2rem, 5vw, 4rem); border-bottom: 1px solid var(--line); }
  .hero-copy { max-width: 760px; }
  .actions { display: flex; flex-wrap: wrap; gap: .65rem; margin-top: 1.5rem; }
  .opening-note { position: relative; display: flex; min-height: 280px; flex-direction: column; justify-content: flex-end; overflow: hidden; padding: 1.4rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--bg-soft); }
  .orbit { position: absolute; top: 1.6rem; right: 1.5rem; width: 142px; height: 142px; border: 1px solid #6a4b82; border-radius: 50%; }
  .orbit::before, .orbit::after { position: absolute; content: ""; border: 1px solid #4a2f63; border-radius: 50%; }
  .orbit::before { inset: 15px; }
  .orbit::after { inset: 31px; }
  .orbit span { position: absolute; top: 42px; left: 42px; width: 56px; height: 56px; border: 1px solid #a98eb6; border-radius: 50%; }
  .orbit i { position: absolute; top: 26px; right: 25px; width: 9px; height: 9px; border-radius: 50%; background: var(--text-soft); }
  .note-label { margin: 0 0 .7rem; color: var(--text-soft); font-size: .68rem; font-weight: 700; letter-spacing: .1em; text-transform: uppercase; }
  blockquote { max-width: 19ch; margin: 0; font-size: clamp(1.3rem, 2vw, 1.7rem); line-height: 1.35; }
  .note-rule { width: 2rem; height: 1px; margin: 1rem 0 .7rem; background: var(--line); }
  .note-caption { margin: 0; color: var(--text-soft); font-size: .8rem; }
  .section-heading { display: flex; justify-content: space-between; align-items: end; gap: 1rem; margin: 2rem 0 1rem; }
  .section-heading h2 { margin: 0; font-size: clamp(1.6rem, 3vw, 2.2rem); font-weight: 500; }
  .text-link, .card-link { min-height: 40px; padding-inline: 0; border: 0; color: var(--text-soft); background: transparent; text-decoration: underline; text-decoration-color: var(--line); text-underline-offset: 4px; }
  .text-link span { padding-left: .25rem; color: var(--text-soft); }
  .feature-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: .75rem; }
  article { position: relative; display: flex; min-height: 250px; flex-direction: column; align-items: flex-start; padding: 1.25rem; border: 1px solid var(--line); border-radius: var(--radius-md); background: var(--surface); }
  article .index { position: absolute; top: 1rem; right: 1rem; color: #8b739e; font: 1.2rem var(--font-serif); font-variant-numeric: tabular-nums; }
  article .eyebrow { margin-top: 1.1rem; margin-bottom: .2rem; font-size: .65rem; }
  article h3 { margin: .1rem 0 .4rem; font-size: 1.4rem; font-weight: 500; }
  article p:not(.eyebrow) { max-width: 36ch; margin: 0 0 1rem; color: var(--text-soft); font-size: .9rem; }
  article .card-link { margin-top: auto; font-size: .85rem; }
  article .card-link span { padding-left: .35rem; color: var(--text-soft); text-decoration: none; }
  @media (max-width: 820px) { .hero { grid-template-columns: minmax(0, 1fr) minmax(220px, .65fr); gap: 1.5rem; } .feature-grid { grid-template-columns: repeat(2,minmax(0,1fr)); } .feature-grid article:last-child { grid-column: 1 / -1; } }
  @media (max-width: 600px) { .hero { grid-template-columns: minmax(0,1fr); min-height: 0; gap: 1.5rem; } .opening-note { min-height: 220px; } .orbit { transform: scale(.8); transform-origin: top right; } .feature-grid { grid-template-columns: minmax(0,1fr); } .feature-grid article:last-child { grid-column: auto; } .section-heading { align-items: flex-start; flex-direction: column; } }
</style>
