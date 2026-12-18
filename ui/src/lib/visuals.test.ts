import { describe, expect, it } from "vitest";
import { sceneBackground, sceneCacheKey } from "./backgrounds";
import { paletteFor } from "./palette";
import { portraitFor } from "./portraits";

describe("visuales locales por semilla", () => {
  it("usa una clave de caché nueva para no reusar fondos anteriores con gradientes", () => {
    expect(sceneCacheKey("chapter")).toBe("lorevinci.scene.background.v3:chapter");
  });
  it("conserva fondo y paleta para la misma semilla", () => {
    expect(sceneBackground("obra:capitulo-1")).toBe(sceneBackground("obra:capitulo-1"));
    expect(paletteFor("obra:capitulo-1")).toEqual(paletteFor("obra:capitulo-1"));
  });
  it("genera SVG vectoriales válidos y retratos sin red", () => {
    const background = decodeURIComponent(sceneBackground("seed").split(",", 2)[1] ?? "");
    const portrait = decodeURIComponent(portraitFor("Ana Sol", "seed").split(",", 2)[1] ?? "");
    expect(background).toContain("<svg");
    expect(background).toContain("seed");
    expect(portrait).toContain("<svg");
    expect(portrait).toContain("AS");
  });
  it("crea imágenes distintas al cambiar la semilla", () => {
    expect(sceneBackground("seed-a")).not.toBe(sceneBackground("seed-b"));
  });
  it("limita el arte a los tokens de marca y no usa gradientes", () => {
    const allowed = new Set([
      "#1b1022", "#251733", "#2f1e40", "#4a2f63", "#f4ecf9", "#cbb9dc",
      "#f0b429", "#241530", "#ffd166", "#74c47c", "#e8b84a", "#e35d6a",
    ]);
    for (let index = 0; index < 64; index += 1) {
      const seed = `palette-${index}`;
      const palette = paletteFor(seed);
      expect([palette.background, palette.ink, palette.accent].every((color) => allowed.has(color))).toBe(true);
      expect(palette.accent).not.toBe("#f0b429");
      const svg = decodeURIComponent(sceneBackground(seed).split(",", 2)[1] ?? "");
      expect(svg).not.toMatch(/gradient/iu);
      expect(svg).not.toContain("#f0b429");
    }
  });
  it("cubre seis composiciones estables sin llamadas externas", () => {
    const scenes = new Set<string>();
    for (let index = 0; index < 64; index += 1) {
      const svg = decodeURIComponent(sceneBackground(`composition-${index}`).split(",", 2)[1] ?? "");
      scenes.add(svg.match(/data-composition="(\d+)"/u)?.[1] ?? "missing");
    }
    expect(scenes).toEqual(new Set(["1", "2", "3", "4", "5", "6"]));
  });
});
