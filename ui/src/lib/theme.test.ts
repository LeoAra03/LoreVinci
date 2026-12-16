import { describe, expect, it } from "vitest";

import {
  BUILTIN_THEMES,
  MIN_CONTRAST,
  TOKEN_KEYS,
  builtinContracts,
  contrastRatio,
  exportThemeJson,
  isHexColor,
  parseCustomTheme,
  validateTheme,
} from "./theme";

describe("contraste WCAG", () => {
  it("blanco sobre negro supera 20:1", () => {
    expect(contrastRatio("#ffffff", "#000000")).toBeGreaterThan(20);
  });

  it("un color inválido devuelve la razón mínima", () => {
    expect(contrastRatio("rojo", "#000000")).toBe(1);
  });
});

describe("temas integrados", () => {
  const contracts = builtinContracts();

  it("son seis familias con variante clara y oscura", () => {
    expect(BUILTIN_THEMES).toHaveLength(6);
    expect(contracts).toHaveLength(12);
    for (const t of BUILTIN_THEMES) {
      expect(isHexColor(t.modes.light.bg)).toBe(true);
      expect(isHexColor(t.modes.dark.bg)).toBe(true);
    }
  });

  it("cada variante cumple el contrato del Anexo N", () => {
    for (const c of contracts) {
      expect(validateTheme(c), `${c.id}/${c.mode}`).toEqual([]);
    }
  });

  it("cada variante declara los quince tokens", () => {
    for (const c of contracts) {
      expect(Object.keys(c.tokens).sort()).toEqual([...TOKEN_KEYS].sort());
    }
  });

  it("todas las variantes cumplen contraste AA en los pares obligatorios", () => {
    for (const c of contracts) {
      for (const [a, b] of [
        ["text", "bg"],
        ["text-soft", "bg-soft"],
        ["accent-ink", "accent"],
      ] as const) {
        expect(
          contrastRatio(c.tokens[a], c.tokens[b]),
          `${c.id}/${c.mode}: ${a}/${b}`,
        ).toBeGreaterThanOrEqual(MIN_CONTRAST);
      }
    }
  });
});

describe("exportación e importación", () => {
  it("exportar e importar un tema conserva el documento", () => {
    const doc = builtinContracts()[0];
    const parsed = parseCustomTheme(exportThemeJson(doc));
    expect(parsed.ok).toBe(true);
    if (parsed.ok) {
      expect(parsed.theme).toEqual(doc);
    }
  });

  it("rechaza JSON inválido con mensaje", () => {
    const parsed = parseCustomTheme("{no es json");
    expect(parsed.ok).toBe(false);
    if (!parsed.ok) {
      expect(parsed.errors[0]).toContain("JSON");
    }
  });

  it("rechaza un tema con contraste insuficiente y explica el par", () => {
    const doc = builtinContracts()[0];
    const broken = {
      ...doc,
      tokens: { ...doc.tokens, text: "#111111", bg: "#222222" },
    };
    const parsed = parseCustomTheme(JSON.stringify(broken));
    expect(parsed.ok).toBe(false);
    if (!parsed.ok) {
      expect(parsed.errors.join(" ")).toContain("contraste");
    }
  });

  it("rechaza un tema con tokens faltantes", () => {
    const parsed = parseCustomTheme(
      JSON.stringify({ id: "x", name: "X", mode: "dark", tokens: { bg: "#000000" } }),
    );
    expect(parsed.ok).toBe(false);
    if (!parsed.ok) {
      expect(parsed.errors.length).toBeGreaterThan(0);
    }
  });
});
