import { sceneBackground, sceneCacheKey } from "./backgrounds";

export interface CachedSceneAsset { mime: string; base64: string }
export interface SceneAssetPort {
  get(key: string): Promise<CachedSceneAsset | null>;
  put(key: string, mime: "image/svg+xml", content: string): Promise<void>;
}

/** Conecta render local, caché persistente y un fallback que nunca bloquea escena. */
export async function loadSceneAsset(seed: string, port: SceneAssetPort): Promise<string> {
  const fallback = sceneBackground(seed);
  const key = sceneCacheKey(seed);
  try {
    const cached = await port.get(key);
    if (cached) return `data:${cached.mime};base64,${cached.base64}`;
    const separator = fallback.indexOf(",");
    const svg = decodeURIComponent(fallback.slice(separator + 1));
    await port.put(key, "image/svg+xml", svg);
  } catch {
    // Error de IPC/caché: la imagen generada local sigue visible.
  }
  return fallback;
}
