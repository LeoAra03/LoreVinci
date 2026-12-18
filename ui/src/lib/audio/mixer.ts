export interface MixerSettings { rate: number; pitch: number; volume: number }

const STORAGE_KEY = "lorevinci.audio.mixer.v1";
const DEFAULTS: MixerSettings = { rate: 1, pitch: 1, volume: 0.9 };

export function normalizeMixer(settings: Partial<MixerSettings>): MixerSettings {
  const finite = (value: unknown, fallback: number) => typeof value === "number" && Number.isFinite(value) ? value : fallback;
  return {
    rate: Math.min(2, Math.max(0.5, finite(settings.rate, DEFAULTS.rate))),
    pitch: Math.min(2, Math.max(0, finite(settings.pitch, DEFAULTS.pitch))),
    volume: Math.min(1, Math.max(0, finite(settings.volume, DEFAULTS.volume))),
  };
}

/** Preferencias de mezcla guardadas localmente; fallo de cuota no bloquea voz. */
export function readMixerSettings(): MixerSettings {
  if (typeof localStorage === "undefined") return { ...DEFAULTS };
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "null");
    return normalizeMixer(raw && typeof raw === "object" ? raw as Partial<MixerSettings> : {});
  } catch {
    return { ...DEFAULTS };
  }
}

export function saveMixerSettings(settings: MixerSettings): MixerSettings {
  const normalized = normalizeMixer(settings);
  if (typeof localStorage !== "undefined") {
    try { localStorage.setItem(STORAGE_KEY, JSON.stringify(normalized)); } catch { /* voz sigue disponible sin persistencia */ }
  }
  return normalized;
}
