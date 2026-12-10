import { produce } from "immer";
import { describe, expect, it } from "vitest";
import clean from "../../../../assets/templates/clean-educational.json";
import * as D from "./design";
import type { Template } from "../types/generated/Template";

const base = clean as unknown as Template;
const edit = (fn: (t: Template) => void) => produce(base, fn);

describe("design roles", () => {
  it("framing round-trips zoom and focus", () => {
    const t = edit((d) => D.setImageFraming(d, 2, 0.25, 0.75));
    const f = D.imageFraming(t);
    expect(f.zoom).toBeCloseTo(2);
    expect(f.px).toBeCloseTo(0.25);
    expect(f.py).toBeCloseTo(0.75);
  });

  it("changing the countdown lengthens the question scene", () => {
    const t = edit((d) => D.setCountdown(d, 10));
    expect(t.item[0].durationMs).toBeGreaterThanOrEqual(600 + 10_000);
  });

  it("answer gap moves pronunciation and definition together", () => {
    const t = edit((d) => D.setAnswerGap(d, 100));
    expect(D.answerGap(t)).toBe(100);
    const spacing = (x: Template) => D.first(x, "Definition")!.transform.y - D.first(x, "Pronunciation")!.transform.y;
    expect(spacing(t)).toBe(spacing(base));
  });

  it("entrance presets rebuild animations on text and photo only", () => {
    const t = edit((d) => D.setEntrance(d, "none", 500, 150));
    expect(D.first(t, "Title")!.animations).toHaveLength(0);
    expect(D.detectEntrance(edit((d) => D.setEntrance(d, "pop", 400, 100))).style).toBe("pop");
  });

  it("hiding an image hides its card", () => {
    const t = edit((d) => D.setVisible(d, ["Photo", "Photo card"], false));
    expect(D.isVisible(t, "Photo")).toBe(false);
  });
});
