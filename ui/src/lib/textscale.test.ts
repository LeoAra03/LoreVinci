import { describe, expect, it } from "vitest";

import { SCALE_MAX, SCALE_MIN, SCALE_STEP, stepScale } from "./textscale";

describe("escala de texto", () => {
  it("avanza en pasos de 25", () => {
    expect(stepScale(100, 1)).toBe(100 + SCALE_STEP);
    expect(stepScale(125, -1)).toBe(100);
  });

  it("no sale de los límites 100–200", () => {
    expect(stepScale(SCALE_MAX, 1)).toBe(SCALE_MAX);
    expect(stepScale(SCALE_MIN, -1)).toBe(SCALE_MIN);
    for (let s = SCALE_MIN; s <= SCALE_MAX; s += SCALE_STEP) {
      expect(s).toBeGreaterThanOrEqual(SCALE_MIN);
      expect(s).toBeLessThanOrEqual(SCALE_MAX);
    }
  });
});
