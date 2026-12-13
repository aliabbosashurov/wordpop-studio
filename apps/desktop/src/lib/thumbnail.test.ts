import { describe, expect, it } from "vitest";
import { parseLines } from "./suggestions";
import { autoHighlight, autoPicks, slotPicks, titleWords, validHighlight } from "./thumbnail";

const rows: Record<string, string>[] = [{ word: "a", image: "/a.png" }, { word: "b", image: "" }, { word: "c", image: "/c.png" }, { word: "d", image: "/d.png" }, { word: "e", image: "/e.png" }];

describe("thumbnail photo picks", () => {
  it("takes the first questions that have a photo", () => {
    expect(autoPicks(rows, 3)).toEqual([0, 2, 3]);
    expect(autoPicks([{ word: "x" }], 3)).toEqual([]);
  });

  it("keeps the user's picks while they are valid", () => {
    expect(slotPicks(rows, [4, 0, 2], 3)).toEqual([4, 0, 2]);
  });

  it("falls back to the automatic picks when a pick is gone or has no photo", () => {
    expect(slotPicks(rows, [1, 0, 2], 3)).toEqual([0, 2, 3]);
    expect(slotPicks(rows.slice(0, 2), [4], 3)).toEqual([0]);
    expect(slotPicks(rows, null, 2)).toEqual([0, 2]);
  });
});

describe("thumbnail title", () => {
  it("splits on any spaces", () => {
    expect(titleWords("  Only 1%  can\nbeat ")).toEqual(["Only", "1%", "can", "beat"]);
    expect(titleWords("")).toEqual([]);
  });

  it("highlights the words with a number unless the user chose", () => {
    expect(autoHighlight("Only 1% can get all 10 right!")).toEqual([1, 5]);
    expect(autoHighlight("Guess the word")).toEqual([]);
    expect(validHighlight("Only 1% can beat", null)).toEqual([1]);
    expect(validHighlight("Only 1% can beat", [0, 3])).toEqual([0, 3]);
  });

  it("drops chosen words that a shorter title no longer has", () => {
    expect(validHighlight("Only 1%", [1, 3])).toEqual([1]);
    expect(validHighlight("", [0])).toEqual([]);
  });
});

describe("suggested titles", () => {
  it("keeps one clean sentence per line", () => {
    expect(parseLines("  Only 1%   can!\n\n  \nGuess it\n")).toEqual(["Only 1% can!", "Guess it"]);
  });
});
