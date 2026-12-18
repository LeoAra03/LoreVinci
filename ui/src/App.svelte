<script lang="ts">
  import { onMount } from "svelte";
  import type { Component } from "svelte";

  import { ROUTES, router, syncRoute } from "./lib/router.svelte";
  import { handleGlobalKeys } from "./lib/shortcuts";
  import { scaleDown, scaleUp } from "./lib/settings.svelte";

  import Codex from "./routes/Codex.svelte";
  import Home from "./routes/Home.svelte";
  import Import from "./routes/Import.svelte";
  import Library from "./routes/Library.svelte";
  import MundoRol from "./routes/MundoRol.svelte";
  import Play from "./routes/Play.svelte";
  import Settings from "./routes/Settings.svelte";
  import Status from "./routes/Status.svelte";
  import Studio from "./routes/Studio.svelte";
  import StudioChapter from "./routes/StudioChapter.svelte";
  import WorldForge from "./routes/WorldForge.svelte";

  const pages: Record<string, Component> = {
    home: Home,
    library: Library,
    studio: Studio,
    "studio-chapter": StudioChapter,
    "mundo-rol": MundoRol,
    play: Play,
    codex: Codex,
    "world-forge": WorldForge,
    import: Import,
    settings: Settings,
    status: Status,
  };

  const iconPaths: Record<string, string> = {
    home: "M3 10.5 12 3l9 7.5M5.5 9v11h13V9M9 20v-6h6v6",
    library: "M4 5.5A2.5 2.5 0 0 1 6.5 3H20v16H6.5A2.5 2.5 0 0 0 4 21.5zM4 5.5v16M8 7h8M8 11h8",
    studio: "M4 4.5h16v15H4zM7.5 8h9M7.5 11.5h9M7.5 15h5M16 16l4.5-4.5 1.5 1.5-4.5 4.5-2 .5z",
    "studio-chapter": "M6 3.5h9l4 4V20H6zM15 3.5V8h4M9 12h7M9 15.5h7",
    "mundo-rol": "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18ZM3.5 12h17M12 3c2.2 2.4 3.3 5.4 3.3 9S14.2 18.6 12 21c-2.2-2.4-3.3-5.4-3.3-9S9.8 5.4 12 3Z",
    play: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18ZM10 8.5l6 3.5-6 3.5z",
    codex: "M4 5.5A2.5 2.5 0 0 1 6.5 3H20v16H6.5A2.5 2.5 0 0 0 4 21.5zM4 5.5v16M8 7h8M8 11h8M8 15h5",
    "world-forge": "m14 6 4-3 3 3-3 4-2-2-5 5M4 20l7-7M4 13l7 7M3 8l5-5 5 5-5 5z",
    import: "M12 3v12M7.5 10.5 12 15l4.5-4.5M4 16v4h16v-4",
    settings: "M12 8.5a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7ZM19.4 13.5l1.1.9-1.2 2.1-1.4-.5a7.5 7.5 0 0 1-1.5.9l-.2 1.5h-2.4l-.4-1.4a7.5 7.5 0 0 1-1.7 0l-.8 1.2-2.1-1.2.5-1.4a7.5 7.5 0 0 1-.9-1.5l-1.5-.2v-2.4l1.4-.4a7.5 7.5 0 0 1 0-1.7l-1.2-.8 1.2-2.1 1.4.5a7.5 7.5 0 0 1 1.5-.9l.2-1.5h2.4l.4 1.4a7.5 7.5 0 0 1 1.7 0l.8-1.2 2.1 1.2-.5 1.4a7.5 7.5 0 0 1 .9 1.5l1.5.2v2.4l-1.4.4a7.5 7.5 0 0 1 0 1.6Z",
    status: "M3 12h4l2.2-6 4.1 12 2.2-6H21",
  };

  let activeLabel = $derived(ROUTES.find((route) => route.id === router.route)?.label ?? "Inicio");

  onMount(() => {
    syncRoute();
    const onHash = (): void => syncRoute();
    window.addEventListener("hashchange", onHash);
    return () => window.removeEventListener("hashchange", onHash);
  });
</script>

<svelte:window onkeydown={(event) => handleGlobalKeys(event, { scaleUp, scaleDown })} />

<a class="skip-link" href="#contenido">Saltar al contenido</a>
<div class="shell">
  <nav class="rail" aria-label="Secciones principales">
    <a class="rail-mark" href="#/home" aria-label="LoreVinci, ir al inicio"><span></span></a>
    <ul>
      {#each ROUTES as route (route.id)}
        <li>
          <a
            href={`#/${route.id}`}
            aria-label={route.label}
            aria-current={router.route === route.id ? "page" : undefined}
            title={route.label}
          >
            <svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
              <path d={iconPaths[route.id]} />
            </svg>
            <span class="nav-label">{route.label}</span>
          </a>
        </li>
      {/each}
    </ul>
  </nav>

  <header class="topbar">
    <div class="brand-lockup">
      <a class="brand" href="#/home">LoreVinci</a>
      <span class="divider" aria-hidden="true"></span>
      <span class="current-section">{activeLabel}</span>
    </div>
    <div class="topbar-meta">
      <span class="offline"><span class="offline-dot" aria-hidden="true"></span>Sin conexión</span>
      <span class="tagline">El Circo Digital</span>
    </div>
  </header>

  <main id="contenido" tabindex="-1">
    {#each [pages[router.route] ?? Home] as Page (router.route)}
      <Page />
    {/each}
  </main>

  <footer class="statusbar">
    <span>Motor local · sin LLM</span>
    <span>Las obras permanecen en este dispositivo</span>
  </footer>
</div>

<style>
  .skip-link {
    position: fixed;
    z-index: 30;
    top: 0.5rem;
    left: 0.5rem;
    transform: translateY(-160%);
    padding: 0.65rem 0.9rem;
    color: var(--accent-ink);
    background: var(--accent);
    border-radius: var(--radius-sm);
    font-weight: 700;
  }

  .skip-link:focus { transform: translateY(0); }

  .shell {
    min-height: 100vh;
    min-height: 100dvh;
    display: grid;
    grid-template-columns: 68px minmax(0, 1fr);
    grid-template-rows: 68px minmax(0, 1fr) 32px;
    grid-template-areas: "rail top" "rail main" "rail status";
  }

  .rail {
    grid-area: rail;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1rem;
    min-height: 100dvh;
    padding: 0.75rem 0.5rem;
    border-right: 1px solid var(--line);
    background: var(--bg-soft);
    z-index: 12;
  }

  .rail-mark {
    display: grid;
    place-items: center;
    width: 40px;
    height: 40px;
    flex: none;
    border-radius: var(--radius-md);
  }

  .rail-mark span {
    width: 18px;
    height: 18px;
    border: 2px solid var(--text-soft);
    border-radius: 50%;
    box-shadow: inset 0 0 0 3px var(--bg-soft);
  }

  .rail ul {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    gap: 0.35rem;
    width: 100%;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .rail li { width: 100%; }

  .rail li a {
    position: relative;
    display: grid;
    place-items: center;
    width: 48px;
    height: 44px;
    margin-inline: auto;
    border-radius: var(--radius-md);
    color: var(--text-soft);
    text-decoration: none;
    transition: color var(--dur-fast) var(--ease), background var(--dur-fast) var(--ease);
  }

  .rail li a:hover { color: var(--text); background: var(--surface); }
  .rail li a[aria-current="page"] { color: var(--accent); background: color-mix(in srgb, var(--accent) 10%, var(--bg-soft)); }
  .rail li a[aria-current="page"]::before { content: ""; position: absolute; left: -8px; top: 9px; bottom: 9px; width: 2px; border-radius: 2px; background: var(--accent); }
  .rail svg { width: 20px; height: 20px; }
  .nav-label { position: absolute; width: 1px; height: 1px; padding: 0; margin: -1px; overflow: hidden; clip: rect(0, 0, 0, 0); white-space: nowrap; border: 0; }

  .topbar {
    grid-area: top;
    position: sticky;
    top: 0;
    z-index: 10;
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 1rem;
    min-width: 0;
    padding: 0 clamp(1rem, 3vw, 2rem);
    border-bottom: 1px solid var(--line);
    background: color-mix(in srgb, var(--bg) 94%, transparent);
    backdrop-filter: blur(12px);
  }

  .brand-lockup, .topbar-meta { display: flex; align-items: center; gap: 0.9rem; min-width: 0; }
  .brand { color: var(--text); font: 700 calc(1.25rem * var(--text-scale)) var(--font-serif); text-decoration: none; letter-spacing: -0.02em; }
  .divider { width: 1px; height: 1.2rem; background: var(--line); }
  .current-section { color: var(--text-soft); font-size: 0.9rem; }
  .offline { display: inline-flex; align-items: center; gap: 0.45rem; padding: 0.35rem 0.65rem; border: 1px solid var(--line); border-radius: var(--radius-full); color: var(--text-soft); font-size: 0.78rem; white-space: nowrap; }
  .offline-dot { width: 0.45rem; height: 0.45rem; border-radius: 50%; background: var(--ok); }
  .tagline { color: var(--text-soft); font-size: 0.82rem; white-space: nowrap; }

  main { grid-area: main; width: 100%; min-width: 0; padding: clamp(1.1rem, 3vw, 2.25rem); overflow-wrap: anywhere; }
  .statusbar { grid-area: status; display: flex; justify-content: space-between; align-items: center; gap: 1rem; min-width: 0; padding: 0.25rem clamp(1rem, 3vw, 2rem); border-top: 1px solid var(--line); color: var(--text-soft); font-size: 0.72rem; }

  @media (max-width: 760px) {
    .shell { grid-template-columns: minmax(0, 1fr); grid-template-rows: 60px 52px minmax(0, 1fr) 30px; grid-template-areas: "top" "rail" "main" "status"; }
    .rail { position: sticky; top: 60px; min-height: 0; height: 52px; flex-direction: row; justify-content: flex-start; gap: 0.4rem; padding: 0.35rem 0.5rem; border-right: 0; border-bottom: 1px solid var(--line); overflow: hidden; }
    .rail-mark { display: none; }
    .rail ul { flex: none; width: max-content; flex-direction: row; align-items: center; gap: 0.25rem; overflow-x: auto; scrollbar-width: thin; overscroll-behavior-x: contain; }
    .rail li { width: auto; }
    .rail li a { display: flex; width: auto; min-width: 42px; height: 40px; gap: 0.45rem; padding-inline: 0.65rem; }
    .rail li a[aria-current="page"]::before { left: 8px; right: 8px; top: auto; bottom: -6px; width: auto; height: 2px; }
    .nav-label { position: static; width: auto; height: auto; margin: 0; overflow: visible; clip: auto; color: inherit; font-size: 0.8rem; white-space: nowrap; }
    .topbar { padding-inline: clamp(0.75rem, 4vw, 1.25rem); }
    main { padding: clamp(1rem, 4vw, 1.5rem); }
  }

  @media (max-width: 480px) {
    .tagline, .divider, .current-section { display: none; }
    .brand { font-size: 1.15rem; }
    .topbar-meta { gap: 0.4rem; }
    .offline { padding: 0.3rem 0.5rem; font-size: 0.72rem; }
    .statusbar { font-size: 0.66rem; }
  }

  @media (prefers-reduced-motion: reduce) {
    .rail li a { transition: none; }
  }
</style>
