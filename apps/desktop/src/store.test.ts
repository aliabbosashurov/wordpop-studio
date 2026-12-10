import { describe, expect, it } from "vitest";
import type { Template } from "./types/generated/Template";
import { useStudio } from "./store";

const base = { name: "A", intro: [], item: [], outro: [], music: [] } as unknown as Template;
const st = () => useStudio.getState();

describe("undo and redo", () => {
  it("steps back and forward through question and design changes", () => {
    useStudio.setState({ template: base, rows: [{ word: "Pencil" }], active: 0, row: { word: "Pencil" } });
    st().addRow();
    expect(st().rows.length).toBe(2);
    st().undo();
    expect(st().rows.length).toBe(1);
    expect(st().canRedo).toBe(true);
    st().redo();
    expect(st().rows.length).toBe(2);

    st().edit((d) => void (d.name = "B"));
    expect(st().template!.name).toBe("B");
    st().undo();
    expect(st().template!.name).toBe("A");
    expect(st().rows.length).toBe(2);
  });

  it("folds a burst of quick edits into one step", () => {
    useStudio.setState({ template: base, rows: [{ word: "Pencil" }], active: 0, row: { word: "Pencil" } });
    for (const n of ["B", "C", "D"]) st().edit((d) => void (d.name = n));
    st().undo();
    expect(st().template!.name).toBe("A");
  });

  it("drops redo history after a new change", () => {
    useStudio.setState({ template: base, rows: [{ word: "Pencil" }], active: 0, row: { word: "Pencil" } });
    st().addRow();
    st().undo();
    st().addRow();
    expect(st().canRedo).toBe(false);
  });
});
