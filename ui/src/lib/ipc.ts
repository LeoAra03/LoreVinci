// Puente IPC de la UI con el shell de escritorio (Anexo E).
//
// Los comandos del contrato usan puntos ("project.create"); Tauri solo admite
// identificadores, así que este módulo traduce al nombre real. Todo comando
// devuelve la envolvente del Anexo E: { ok: true, data } o
// { ok: false, code, message, recoverable }.
//
// En el navegador (sin shell) hay una fachada de desarrollo opcional y, en su
// defecto, un error controlado con "sin_shell": la UI nunca se rompe sola.

import { invoke as tauriInvoke } from "@tauri-apps/api/core";

export type Envelope<T = unknown> =
  | { ok: true; data: T }
  | {
      ok: false;
      code: string;
      message: string;
      recoverable: boolean;
    };

export interface ProjectSummary {
  id: string;
  title: string;
  slug: string;
  kind: string;
  status: string;
  seed: string;
  pov: string;
  tense: string;
  target_pages: number;
  words_per_page: number;
  canon_sealed: boolean;
  created_at: string;
  updated_at: string;
}

const COMMANDS: Record<string, string> = {
  "project.create": "project_create",
  "project.list": "project_list",
  "project.open": "project_open",
  "project.save": "project_save",
  "project.close": "project_close",
  "project.rename": "project_rename",
  "project.delete": "project_delete",
  "project.snapshot": "project_snapshot",
  "project.restore": "project_restore",
  "project.export": "project_export",
  "project.import": "project_import",
  "turn.resolve": "turn_resolve",
  "preset.list": "preset_list",
  "world.compile": "world_compile",
  "world.draft.create": "world_draft_create",
  "world.draft.list": "world_draft_list",
  "world.draft.close": "world_draft_close",
  "world.draft.reroll": "world_draft_reroll",
  "world.draft.pin": "world_draft_pin",
  "world.draft.edit": "world_draft_edit",
  "world.draft.discard": "world_draft_discard",
  "world.seal": "world_seal",
  "studio.get": "studio_get",
  "studio.export": "studio_export",
  "studio.chapter.save": "studio_chapter_save",
  "studio.chapter.draft": "studio_chapter_draft",
  "studio.chapter.revise": "studio_chapter_revise",
  "studio.chapter.reviseSelection": "studio_chapter_revise_selection",
  "visual.asset.get": "visual_asset_get",
  "visual.asset.put": "visual_asset_put",
  "setting.get": "setting_get",
  "setting.set": "setting_set",
};

/** ¿Estamos dentro de la ventana de Tauri? */
export function isTauri(): boolean {
  return (
    typeof window !== "undefined" && "__TAURI_INTERNALS__" in window
  );
}

type Fallback = (args: Record<string, unknown>) => unknown;
let fallbacks: Record<string, Fallback> = {};

/** Fachada de desarrollo para pruebas en navegador (sin escritorio). */
export function setIpcFallbacks(map: Record<string, Fallback>): void {
  fallbacks = map;
}

export async function ipc<T = unknown>(
  name: string,
  args: Record<string, unknown> = {},
): Promise<Envelope<T>> {
  const command = COMMANDS[name];
  if (!command) {
    return {
      ok: false,
      code: "desconocido",
      message: `comando desconocido: ${name}`,
      recoverable: false,
    };
  }
  if (isTauri()) {
    try {
      return await tauriInvoke<Envelope<T>>(command, args);
    } catch (error) {
      return {
        ok: false,
        code: "transporte",
        message: String(error),
        recoverable: true,
      };
    }
  }
  const fallback = fallbacks[name];
  if (fallback) {
    try {
      return { ok: true, data: fallback(args) as T };
    } catch (error) {
      return {
        ok: false,
        code: "desarrollo",
        message: String(error),
        recoverable: true,
      };
    }
  }
  return {
    ok: false,
    code: "sin_shell",
    message: "la ventana no está conectada al escritorio de LoreVinci",
    recoverable: true,
  };
}
