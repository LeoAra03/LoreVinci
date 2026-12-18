import { afterEach, describe, expect, it } from "vitest";
import { ipc, setIpcFallbacks } from "./ipc";

afterEach(() => setIpcFallbacks({}));

describe("puente local de IPC", () => {
  it("falla de forma controlada cuando no está conectada la aplicación nativa", async () => {
    await expect(ipc("project.list")).resolves.toMatchObject({
      ok: false,
      code: "sin_shell",
      recoverable: true,
    });
  });

  it("permite probar operaciones locales con un adaptador explícito", async () => {
    setIpcFallbacks({ "project.list": () => ({ projects: [] }) });
    await expect(ipc("project.list")).resolves.toEqual({
      ok: true,
      data: { projects: [] },
    });
  });

  it("convierte errores del adaptador en una respuesta recuperable", async () => {
    setIpcFallbacks({ "project.list": () => { throw new Error("store unavailable"); } });
    await expect(ipc("project.list")).resolves.toMatchObject({
      ok: false,
      code: "desarrollo",
      recoverable: true,
    });
  });

  it("rechaza comandos no declarados sin invocar servicios externos", async () => {
    setIpcFallbacks({ "unknown.remote": () => { throw new Error("no debe ejecutarse"); } });
    await expect(ipc("unknown.remote")).resolves.toMatchObject({
      ok: false,
      code: "desconocido",
      recoverable: false,
    });
  });
});
