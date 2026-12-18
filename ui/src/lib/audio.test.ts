import { describe, expect, it } from "vitest";
import { speak } from "./tts";
import { normalizeMixer } from "./audio/mixer";

describe("voz local y degradable", () => {
  it("no crea una utterance para texto vacío", () => {
    expect(speak("   ")).toBe("empty");
  });
  it("degrada con claridad cuando el runtime no ofrece voz del sistema", () => {
    expect(speak("lectura local")).toBe("unsupported");
  });
  it("limita velocidad, tono y volumen a rangos válidos", () => {
    expect(normalizeMixer({ rate: 9, pitch: -4, volume: 3 })).toEqual({ rate: 2, pitch: 0, volume: 1 });
    expect(normalizeMixer({ rate: Number.NaN, pitch: Number.POSITIVE_INFINITY })).toEqual({ rate: 1, pitch: 1, volume: 0.9 });
  });
});
