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
  };

  onMount(() => {
    syncRoute();
    const onHash = (): void => syncRoute();
    window.addEventListener("hashchange", onHash);
    return () => window.removeEventListener("hashchange", onHash);
  });
</script>

<svelte:window onkeydown={(event) => handleGlobalKeys(event, { scaleUp, scaleDown })} />

<div class="shell">
  <header class="topbar">
    <a class="brand" href="#/home">LoreVinci</a>
    <span class="tagline">El Circo Digital</span>
  </header>

  <nav aria-label="Secciones">
    <ul>
      {#each ROUTES as route (route.id)}
        <li>
          <a
            href={`#/${route.id}`}
            aria-current={router.route === route.id ? "page" : undefined}
          >
            {route.label}
          </a>
        </li>
      {/each}
    </ul>
  </nav>

  <main id="contenido">
    {#each [pages[router.route] ?? Home] as Page (router.route)}
      <Page />
    {/each}
  </main>
</div>

<style>
  .shell {
    min-height: 100vh;
    display: grid;
    grid-template-columns: 232px minmax(0, 1fr);
    grid-template-rows: auto 1fr;
    grid-template-areas:
      "top top"
      "nav main";
  }

  .topbar {
    grid-area: top;
    display: flex;
    align-items: baseline;
    gap: var(--sp-2);
    padding: var(--sp-2) var(--sp-3);
    border-bottom: 1px solid var(--line);
    background: var(--bg-soft);
    position: sticky;
    top: 0;
    z-index: 10;
  }

  .brand {
    font-family: var(--font-serif);
    font-size: calc(1.35rem * var(--text-scale));
    font-weight: 700;
    color: var(--text);
    text-decoration: none;
  }

  .tagline {
    color: var(--text-soft);
    font-size: calc(0.85rem * var(--text-scale));
  }

  nav {
    grid-area: nav;
    border-right: 1px solid var(--line);
    padding: var(--sp-2);
    background: var(--bg-soft);
  }

  nav ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    position: sticky;
    top: 64px;
  }

  nav a {
    display: block;
    padding: var(--sp-2);
    border-radius: var(--radius-md);
    color: var(--text-soft);
    text-decoration: none;
    min-height: 36px;
  }

  nav a:hover {
    background: var(--surface);
    color: var(--text);
  }

  nav a[aria-current="page"] {
    background: var(--accent);
    color: var(--accent-ink);
    font-weight: 600;
  }

  main {
    grid-area: main;
    padding: var(--sp-4);
    min-width: 0;
  }
</style>
