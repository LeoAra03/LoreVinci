// Ajustes de apariencia con persistencia local y aplicación al documento.
//
// La persistencia vive en el almacén del webview (localStorage) durante F1;
// con el crate `store` (SQLite) se moverá a la capa de comandos sin tocar la
// UI: aquí solo cambia la función de lectura/escritura.

import {
  BUILTIN_THEMES,
  builtinById,
  type ThemeContract,
  type ThemeMode,
  type ThemeTokens,
  TOKEN_KEYS,
} from "./theme";
import { stepScale } from "./textscale";

export type ModeSetting = ThemeMode | "auto";

export interface Settings {
  themeId: string;
  mode: ModeSetting;
  scale: number;
  customThemes: ThemeContract[];
}

const STORAGE_KEY = "lorevinci.settings.v1";

function defaults(): Settings {
  return {
    themeId: "circo",
    mode: "auto",
    scale: 100,
    customThemes: [],
  };
}

function load(): Settings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return defaults();
    const parsed = JSON.parse(raw) as Partial<Settings>;
    return {
      themeId: typeof parsed.themeId === "string" ? parsed.themeId : "circo",
      mode:
        parsed.mode === "light" || parsed.mode === "dark" || parsed.mode === "auto"
          ? parsed.mode
          : "auto",
      scale: (() => {
        const s = typeof parsed.scale === "number" ? Math.round(parsed.scale / 25) * 25 : 100;
        return Math.min(200, Math.max(100, s));
      })(),
      customThemes: Array.isArray(parsed.customThemes) ? parsed.customThemes : [],
    };
  } catch {
    return defaults();
  }
}

export const settings = $state<Settings>(load());

function persist(): void {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings));
  } catch {
    // El almacén puede estar lleno o bloqueado: la sesión sigue funcionando.
  }
}

function systemDark(): boolean {
  return (
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-color-scheme: dark)").matches
  );
}

function resolvedMode(): ThemeMode {
  if (settings.mode === "auto") return systemDark() ? "dark" : "light";
  return settings.mode;
}

/** Contrato activo (para el editor y el selector). */
export function currentContract(): ThemeContract | null {
  if (settings.themeId.startsWith("custom:")) {
    return (
      settings.customThemes.find((t) => t.id === settings.themeId.slice(7)) ?? null
    );
  }
  const builtin = builtinById(settings.themeId) ?? BUILTIN_THEMES[0];
  return {
    id: builtin.id,
    name: builtin.name,
    mode: resolvedMode(),
    tokens: builtin.modes[resolvedMode()],
  };
}

function currentTokens(): ThemeTokens {
  const custom = currentContract();
  if (custom && settings.themeId.startsWith("custom:")) return custom.tokens;
  const builtin = builtinById(settings.themeId) ?? BUILTIN_THEMES[0];
  return builtin.modes[resolvedMode()];
}

/** Aplica tema, modo y escala al documento. */
export function applyAppearance(): void {
  const root = document.documentElement;
  const tokens = currentTokens();
  root.dataset.theme = settings.themeId;
  root.dataset.mode = settings.themeId.startsWith("custom:")
    ? (currentContract()?.mode ?? "dark")
    : resolvedMode();
  for (const key of TOKEN_KEYS) {
    root.style.setProperty(`--${key}`, tokens[key]);
  }
  root.style.setProperty("--text-scale", String(settings.scale / 100));
}

/** Lectura inicial al arrancar, antes de pintar. */
export function initSettings(): void {
  applyAppearance();
  if (typeof window !== "undefined") {
    window
      .matchMedia("(prefers-color-scheme: dark)")
      .addEventListener("change", () => {
        if (settings.mode === "auto") applyAppearance();
      });
  }
}

export function setTheme(id: string): void {
  settings.themeId = id;
  persist();
  applyAppearance();
}

export function setMode(mode: ModeSetting): void {
  settings.mode = mode;
  persist();
  applyAppearance();
}

export function setScale(scale: number): void {
  settings.scale = scale;
  persist();
  applyAppearance();
}

export function scaleUp(): void {
  setScale(stepScale(settings.scale, 1));
}

export function scaleDown(): void {
  setScale(stepScale(settings.scale, -1));
}

/** Guarda (o actualiza) un tema personalizado validado por el editor. */
export function saveCustomTheme(theme: ThemeContract): void {
  const index = settings.customThemes.findIndex((t) => t.id === theme.id);
  if (index >= 0) {
    settings.customThemes[index] = theme;
  } else {
    settings.customThemes.push(theme);
  }
  persist();
  setTheme(`custom:${theme.id}`);
}

export function removeCustomTheme(id: string): void {
  settings.customThemes = settings.customThemes.filter((t) => t.id !== id);
  persist();
  if (settings.themeId === `custom:${id}`) setTheme("circo");
}
