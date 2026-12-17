// Temas de LoreVinci — contrato del Anexo N.
//
// Cada tema integrado es una familia con variante clara y oscura; el modo
// (claro, oscuro, automático) se elige por separado del tema. Un tema
// personalizado es un documento del Anexo N (un modo, quince tokens) y se
// exporta e importa en ese mismo formato.

import brasaDarkJson from "../styles/themes/brasa-dark.json";
import brasaLightJson from "../styles/themes/brasa-light.json";
import bosqueDarkJson from "../styles/themes/bosque-dark.json";
import bosqueLightJson from "../styles/themes/bosque-light.json";
import circoDarkJson from "../styles/themes/circo-dark.json";
import circoLightJson from "../styles/themes/circo-light.json";
import hieloDarkJson from "../styles/themes/hielo-dark.json";
import hieloLightJson from "../styles/themes/hielo-light.json";
import salDarkJson from "../styles/themes/sal-dark.json";
import salLightJson from "../styles/themes/sal-light.json";
import tintaDarkJson from "../styles/themes/tinta-dark.json";
import tintaLightJson from "../styles/themes/tinta-light.json";

export type ThemeMode = "light" | "dark";

export interface ThemeTokens {
  bg: string;
  "bg-soft": string;
  surface: string;
  text: string;
  "text-soft": string;
  accent: string;
  "accent-ink": string;
  line: string;
  focus: string;
  ok: string;
  warn: string;
  bad: string;
  "ok-ink": string;
  "warn-ink": string;
  "bad-ink": string;
}

/** Documento de tema del Anexo N (formato de exportación e importación). */
export interface ThemeContract {
  id: string;
  name: string;
  mode: ThemeMode;
  tokens: ThemeTokens;
}

/** Tema integrado: familia con variante clara y oscura. */
export interface BuiltinTheme {
  id: string;
  name: string;
  modes: Record<ThemeMode, ThemeTokens>;
}

export const TOKEN_KEYS: (keyof ThemeTokens)[] = [
  "bg",
  "bg-soft",
  "surface",
  "text",
  "text-soft",
  "accent",
  "accent-ink",
  "line",
  "focus",
  "ok",
  "warn",
  "bad",
  "ok-ink",
  "warn-ink",
  "bad-ink",
];

/** Pares que deben cumplir contraste AA (4,5:1). */
export const CONTRAST_PAIRS: [keyof ThemeTokens, keyof ThemeTokens][] = [
  ["text", "bg"],
  ["text-soft", "bg-soft"],
  ["accent-ink", "accent"],
  ["ok-ink", "ok"],
  ["warn-ink", "warn"],
  ["bad-ink", "bad"],
];

export const MIN_CONTRAST = 4.5;

const HEX = /^#[0-9a-fA-F]{6}$/;

export function isHexColor(value: string): boolean {
  return HEX.test(value);
}

function luminance(hex: string): number {
  const h = hex.slice(1);
  const channel = (i: number): number => {
    const c = parseInt(h.slice(i, i + 2), 16) / 255;
    return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
  };
  return 0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4);
}

/** Contraste WCAG entre dos colores hexadecimales (razón 1..21). */
export function contrastRatio(a: string, b: string): number {
  if (!isHexColor(a) || !isHexColor(b)) return 1;
  const l1 = luminance(a);
  const l2 = luminance(b);
  const hi = Math.max(l1, l2);
  const lo = Math.min(l1, l2);
  return (hi + 0.05) / (lo + 0.05);
}

/**
 * Valida un documento de tema: quince tokens, colores válidos y contraste AA
 * en los pares obligatorios. Devuelve los mensajes de rechazo (vacío si vale).
 */
export function validateTheme(theme: ThemeContract): string[] {
  const errors: string[] = [];
  if (!theme.id || typeof theme.id !== "string") {
    errors.push("el tema necesita un id");
  }
  if (!theme.name || typeof theme.name !== "string") {
    errors.push("el tema necesita un nombre");
  }
  if (theme.mode !== "light" && theme.mode !== "dark") {
    errors.push("el modo debe ser light o dark");
  }
  const tokens = theme.tokens ?? ({} as Partial<ThemeTokens>);
  for (const key of TOKEN_KEYS) {
    const value = tokens[key];
    if (typeof value !== "string" || !isHexColor(value)) {
      errors.push(`falta un color válido en «${key}» (formato #rrggbb)`);
    }
  }
  if (errors.length > 0) return errors;
  for (const [a, b] of CONTRAST_PAIRS) {
    const ratio = contrastRatio(tokens[a]!, tokens[b]!);
    if (ratio < MIN_CONTRAST) {
      errors.push(
        `contraste insuficiente entre «${a}» y «${b}»: ${ratio.toFixed(2)} < ${MIN_CONTRAST}`,
      );
    }
  }
  return errors;
}

function fromJson(raw: unknown): ThemeContract {
  return raw as ThemeContract;
}

const CONTRACTS: ThemeContract[] = [
  fromJson(circoDarkJson),
  fromJson(circoLightJson),
  fromJson(salLightJson),
  fromJson(salDarkJson),
  fromJson(brasaDarkJson),
  fromJson(brasaLightJson),
  fromJson(tintaLightJson),
  fromJson(tintaDarkJson),
  fromJson(bosqueDarkJson),
  fromJson(bosqueLightJson),
  fromJson(hieloLightJson),
  fromJson(hieloDarkJson),
];

/** Los seis temas integrados, cada uno con sus variantes clara y oscura. */
export const BUILTIN_THEMES: BuiltinTheme[] = [
  "circo",
  "sal",
  "brasa",
  "tinta",
  "bosque",
  "hielo",
].map((id) => {
  const family = CONTRACTS.filter((c) => c.id === id);
  const name = family[0]?.name ?? id;
  return {
    id,
    name,
    modes: {
      light: family.find((c) => c.mode === "light")!.tokens,
      dark: family.find((c) => c.mode === "dark")!.tokens,
    },
  };
});

export function builtinById(id: string): BuiltinTheme | undefined {
  return BUILTIN_THEMES.find((t) => t.id === id);
}

/** Todos los documentos integrados (uno por variante) para validar/exportar. */
export function builtinContracts(): ThemeContract[] {
  return BUILTIN_THEMES.flatMap((t) => [
    { id: t.id, name: t.name, mode: "light" as ThemeMode, tokens: t.modes.light },
    { id: t.id, name: t.name, mode: "dark" as ThemeMode, tokens: t.modes.dark },
  ]);
}

/** Serializa un tema en el formato de exportación del Anexo N. */
export function exportThemeJson(theme: ThemeContract): string {
  return JSON.stringify(theme, null, 2) + "\n";
}

/** Analiza un tema importado; rechaza con mensajes si no cumple el contrato. */
export function parseCustomTheme(
  text: string,
): { ok: true; theme: ThemeContract } | { ok: false; errors: string[] } {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch {
    return { ok: false, errors: ["el archivo no es JSON válido"] };
  }
  const theme = fromJson(raw);
  const errors = validateTheme(theme);
  if (errors.length > 0) {
    return { ok: false, errors };
  }
  return { ok: true, theme };
}
