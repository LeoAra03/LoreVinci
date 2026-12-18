import { describe, expect, it } from "vitest";
import { sceneCacheKey } from "./backgrounds";
import { loadSceneAsset } from "./sceneAsset";

describe("flujo integrado de caché visual", () => {
  it("genera offline, persiste y reutiliza el SVG desde el puerto de recursos", async () => {
    const database = new Map<string, { mime: string; base64: string }>();
    const writes: string[] = [];
    const port = {
      async get(key: string) { return database.get(key) ?? null; },
      async put(key: string, mime: "image/svg+xml", content: string) {
        writes.push(key);
        database.set(key, { mime, base64: btoa(content) });
      },
    };
    const seed = "project-1:chapter-1";
    const first = await loadSceneAsset(seed, port);
    expect(first).toMatch(/^data:image\/svg\+xml;charset=utf-8,/u);
    expect(writes).toEqual([sceneCacheKey(seed)]);
    const second = await loadSceneAsset(seed, port);
    expect(second).toMatch(/^data:image\/svg\+xml;base64,/u);
    expect(writes).toHaveLength(1);
    expect(atob(database.get(sceneCacheKey(seed))?.base64 ?? "")).toContain("<svg");
  });

  it("no bloquea ni elimina el fallback cuando la caché persistente falla", async () => {
    const fallback = await loadSceneAsset("offline", {
      async get() { throw new Error("SQLite no disponible"); },
      async put() { throw new Error("cuota llena"); },
    });
    expect(decodeURIComponent(fallback)).toContain("<svg");
  });
});
