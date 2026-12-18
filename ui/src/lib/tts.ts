export type SpeechResult = "started" | "unsupported" | "empty";

/** Voz del sistema, opcional y local; no llama a servicios de terceros. */
export interface VoiceMix { rate: number; pitch: number; volume: number }

export function speak(text: string, lang = "es-CL", mix: VoiceMix = { rate: 1, pitch: 1, volume: 1 }): SpeechResult {
  const normalized = text.trim();
  if (!normalized) return "empty";
  if (typeof window === "undefined" || !("speechSynthesis" in window) || typeof SpeechSynthesisUtterance === "undefined") return "unsupported";
  stopSpeaking();
  const utterance = new SpeechSynthesisUtterance(normalized.slice(0, 20_000));
  utterance.lang = lang;
  utterance.rate = Math.min(2, Math.max(0.5, mix.rate));
  utterance.pitch = Math.min(2, Math.max(0, mix.pitch));
  utterance.volume = Math.min(1, Math.max(0, mix.volume));
  window.speechSynthesis.speak(utterance);
  return "started";
}

export function pauseSpeaking(): void {
  if (typeof window !== "undefined" && "speechSynthesis" in window) window.speechSynthesis.pause();
}

export function resumeSpeaking(): void {
  if (typeof window !== "undefined" && "speechSynthesis" in window) window.speechSynthesis.resume();
}

export function stopSpeaking(): void {
  if (typeof window !== "undefined" && "speechSynthesis" in window) window.speechSynthesis.cancel();
}
