export type SpeechResult = "started" | "unsupported" | "empty";

/** Voz del sistema, opcional y local; no llama a servicios de terceros. */
export function speak(text: string, lang = "es-CL"): SpeechResult {
  const normalized = text.trim();
  if (!normalized) return "empty";
  if (typeof window === "undefined" || !("speechSynthesis" in window) || typeof SpeechSynthesisUtterance === "undefined") return "unsupported";
  stopSpeaking();
  const utterance = new SpeechSynthesisUtterance(normalized.slice(0, 20_000));
  utterance.lang = lang;
  window.speechSynthesis.speak(utterance);
  return "started";
}

export function stopSpeaking(): void {
  if (typeof window !== "undefined" && "speechSynthesis" in window) window.speechSynthesis.cancel();
}
