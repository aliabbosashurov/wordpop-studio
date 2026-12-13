import { describe, expect, it } from "vitest";
import { aiPrompt, buildJob, fileNameFor, findSound, fitJob, formatFor, type JobSpec, imagePaths, parseSpec, sampleSpec, soundRef } from "./jobSpec";
import type { AssetEntry } from "../types/generated/AssetEntry";
import { formatOf, parseFormat } from "./format";
import type { Template } from "../types/generated/Template";

const text = (name: string, content: string) => ({
  id: name, name, opacity: 1, visible: true, locked: false, timing: { startMs: 0 }, animations: [],
  transform: { x: 0, y: 0, width: 1, height: 1, rotation: 0, scale: 1 },
  content: { type: "text", content, style: { font: { family: "A", weight: 400, italic: false }, size: 10, color: "#FFFFFF", align: "center", verticalAlign: "middle", letterSpacing: 0, lineHeight: 1, case: "none" }, autoFit: { enabled: true, minSize: 4 } },
});

const flag = { id: "f", name: "Flag", opacity: 1, visible: true, locked: false, timing: { startMs: 0 }, animations: [], transform: { x: 0, y: 0, width: 1, height: 1, rotation: 0, scale: 1 }, content: { type: "image", source: { scope: "builtin", path: "flags/us.png" }, fit: "cover", cornerRadius: 0 } };

const template = (name: string): Template =>
  ({
    id: name, name, canvas: { width: 1080, height: 1920 }, intro: [], music: [], outro: [{ elements: [text("Headline", "Bye"), text("Call to action", "Follow")], durationMs: 1000 }],
    item: [{ durationMs: 4000, elements: [text("Title", "What is this called?"), flag], audio: [] }, { durationMs: 1500, elements: [], audio: [] }],
  }) as unknown as Template;

const templates = [template("Alpha"), template("Beta")];

describe("jobSpec", () => {
  it("builds a complete sample from the current design", () => {
    const s = sampleSpec(templates[0]!, [{ word: "Pencil", pronunciation: "/p/" }]);
    expect(s.template).toBe("Alpha");
    expect(s.title).toBe("What is this called?");
    expect(s.closing).toEqual({ headline: "Bye", callToAction: "Follow" });
    expect(s.flag).toBe("us");
    expect(s.answerSeconds).toBe(1.5);
    expect(s.videos[0]!.entries.length).toBe(2);
  });

  it("round-trips the sample through the parser", () => {
    const sample = sampleSpec(templates[0]!, [{ word: "Pencil" }]);
    expect(parseSpec(JSON.stringify(sample), templates).errors).toEqual([]);
  });

  it("reports every problem at once", () => {
    const bad = JSON.stringify({ template: "Nope", flag: "xx", videos: [{ name: "a", entries: [{ word: "" }] }] });
    expect(parseSpec(bad, templates).errors.length).toBe(3);
    expect(parseSpec("{", templates).errors[0]).toContain("Not valid JSON");
    expect(parseSpec(JSON.stringify({ answerSeconds: 30, videos: [{ name: "a", entries: [{ word: "x" }] }] }), templates).errors[0]).toContain("answerSeconds");
  });

  it("applies overrides, flag aliases and per-video flags", () => {
    const spec = { template: "beta", flag: "German", title: "Wie heißt das?", answerSeconds: 2, videos: [{ name: "v", flag: "fr", entries: [{ word: " Cat ", image: "/x.png", removeBackground: true }] }] };
    const { spec: ok } = parseSpec(JSON.stringify(spec), templates);
    const job = buildJob(ok!, ok!.videos[0]!, templates, templates[0]!);
    expect(job.template.name).toBe("Beta");
    expect((job.template.item[0]!.elements[0]!.content as { content: string }).content).toBe("Wie heißt das?");
    expect(JSON.stringify(job.template)).toContain("flags/fr.png");
    expect(job.template.item[1]!.durationMs).toBe(2000);
    expect(job.rows).toEqual([{ word: "Cat", pronunciation: "", image: "/x.png", remove_bg: "1" }]);
    expect(imagePaths(ok!)).toEqual(["/x.png"]);
  });

  it("applies the photo fit per answer, with a spec default", () => {
    const spec = { fit: "fit", videos: [{ name: "v", entries: [{ word: "Cat", image: "/c.png" }, { word: "Dog", image: "/d.png", fit: "fill" }] }] };
    const { spec: ok, errors } = parseSpec(JSON.stringify(spec), templates);
    expect(errors).toEqual([]);
    const job = buildJob(ok!, ok!.videos[0]!, templates, templates[0]!);
    expect(job.rows.map((r) => r.fit)).toEqual(["fit", "fill"]);
    expect(parseSpec(JSON.stringify({ videos: [{ name: "v", entries: [{ word: "a", fit: "zoom" }] }] }), templates).errors.length).toBe(1);
  });

  it("understands exactly 9x16 and 16x9", () => {
    expect(parseFormat("9x16")).toBe("vertical");
    expect(parseFormat("16x9")).toBe("horizontal");
    for (const other of ["9:16", "16:9", "vertical", "horizontal", "Shorts", "YouTube", "square"]) expect(parseFormat(other)).toBeUndefined();
    expect(parseFormat(3)).toBeUndefined();
    expect(formatOf({ canvas: { width: 1920, height: 1080 } } as Template)).toBe("horizontal");
    expect(formatOf({ canvas: { width: 1080, height: 1920 } } as Template)).toBe("vertical");
  });

  it("puts the format in the sample and validates it", () => {
    expect(sampleSpec(templates[0]!, [{ word: "Pencil" }]).format).toBe("9x16");
    const spec = (extra: object) => JSON.stringify({ ...extra, videos: [{ name: "a", entries: [{ word: "x" }] }] });
    expect(parseSpec(spec({ format: "16x9" }), templates).errors).toEqual([]);
    expect(parseSpec(spec({ format: "horizontal" }), templates).errors[0]).toContain("Unknown format");
    expect(parseSpec(spec({ format: "cinema" }), templates).errors[0]).toContain("Unknown format");
    const bad = JSON.stringify({ videos: [{ name: "a", format: "tall?", entries: [{ word: "x" }] }] });
    expect(parseSpec(bad, templates).errors[0]).toContain("videos[0].format");
  });

  it("picks the format per video, then per spec, then from the design being edited", () => {
    const raw = { format: "16x9", videos: [{ name: "a", entries: [{ word: "x" }] }, { name: "b", format: "9x16", entries: [{ word: "y" }] }] };
    const { spec } = parseSpec(JSON.stringify(raw), templates);
    expect(formatFor(spec!, spec!.videos[0]!, templates[0]!)).toBe("horizontal");
    expect(formatFor(spec!, spec!.videos[1]!, templates[0]!)).toBe("vertical");
    const none = parseSpec(JSON.stringify({ videos: [{ name: "a", entries: [{ word: "x" }] }] }), templates).spec!;
    expect(formatFor(none, none.videos[0]!, templates[0]!)).toBe("vertical");
    const wide = { ...templates[0]!, canvas: { width: 1920, height: 1080 } } as Template;
    expect(formatFor(none, none.videos[0]!, wide)).toBe("horizontal");
  });

  it("lays the built template out for the video's format", async () => {
    const { spec } = parseSpec(JSON.stringify({ format: "16x9", videos: [{ name: "a", entries: [{ word: "x" }] }] }), templates);
    const job = buildJob(spec!, spec!.videos[0]!, templates, templates[0]!);
    expect(job.format).toBe("horizontal");
    const calls: number[][] = [];
    const fitted = await fitJob(job, async (ts, w, h) => (calls.push([ts.length, w, h]), ts.map((t) => ({ ...t, canvas: { ...t.canvas, width: w, height: h } }))));
    expect(calls).toEqual([[1, 1920, 1080]]);
    expect(fitted.template.canvas).toMatchObject({ width: 1920, height: 1080 });
  });

  it("names the files", () => {
    const one = { videos: [{ name: "A", entries: [{ word: "x" }] }] } as JobSpec;
    expect(fileNameFor(one, one.videos[0]!, 0)).toBeUndefined(); // the app numbers it: video-001, …
    expect(fileNameFor(one, one.videos[0]!, 0, "{name}")).toBe("A");
    const many = { fileName: "Quiz", videos: [{ name: "A", entries: [] }, { name: "B", entries: [] }] } as JobSpec;
    expect(fileNameFor(many, many.videos[1]!, 1)).toBe("Quiz 2");
    expect(fileNameFor({ ...many, fileName: "{n} - {name}" }, many.videos[1]!, 1)).toBe("2 - B");
  });

  it("writes an AI prompt that embeds the sample", () => {
    const prompt = aiPrompt(sampleSpec(templates[0]!, [{ word: "Pencil" }]));
    expect(prompt).toContain('"videos"');
    expect(prompt).toContain('"format"');
    expect(prompt).toContain("16x9");
  });
});

const sound = (fileName: string, scope: "builtin" | "library" = "builtin", kind = "sound"): AssetEntry =>
  ({ id: `${scope}:${fileName}`, kind, category: "transitions", scope, path: `sounds/transitions/${fileName}`, fileName, displayName: fileName.replace(/\.\w+$/, ""), hash: "h", status: { type: "ok" } }) as unknown as AssetEntry;
const assets = [sound("whoosh-1.wav"), sound("whoosh.wav"), sound("whoosh-1.wav", "library"), sound("calm.mp3", "builtin", "music")];

describe("sounds by name", () => {
  it("finds a sound by file name, ignoring case and the extension, and prefers the user's library", () => {
    expect(findSound(assets, "whoosh.wav")?.path).toBe("sounds/transitions/whoosh.wav");
    expect(findSound(assets, "WHOOSH-1")?.scope).toBe("library");
    expect(findSound(assets, "calm.mp3")?.kind).toBe("music");
    expect(findSound(assets, "nope.wav")).toBeUndefined();
  });

  it("tells keep, silence and a file apart", () => {
    expect(soundRef(assets, undefined)).toBeUndefined();
    expect(soundRef(assets, "")).toBeUndefined();
    expect(soundRef(assets, "none")).toBeNull();
    expect(soundRef(assets, "/Users/me/pop.wav")).toEqual({ scope: "absolute", path: "/Users/me/pop.wav" });
    expect(soundRef(assets, "whoosh.wav")?.scope).toBe("builtin");
  });

  it("rejects unknown names and suggests close ones", () => {
    const e = parseSpec(JSON.stringify({ revealSound: "whoosh-9.wav", videos: [{ name: "a", entries: [{ word: "x" }] }] }), templates, assets).errors;
    expect(e).toHaveLength(1);
    expect(e[0]).toContain("revealSound");
    const near = parseSpec(JSON.stringify({ closingSound: "whoosh-1", videos: [{ name: "a", entries: [{ word: "x" }] }] }), templates, assets);
    expect(near.errors).toEqual([]);
  });

  it("puts the chosen sounds on the design and leaves the rest alone", () => {
    const raw = { revealSound: "whoosh.wav", closingSound: "none", videos: [{ name: "v", entries: [{ word: "x" }] }] };
    const { spec } = parseSpec(JSON.stringify(raw), templates, assets);
    const base = structuredClone(templates[0]!);
    base.item[1]!.elements.push(text("Word", "x") as never);
    const t = buildJob(spec!, spec!.videos[0]!, templates, base, assets).template;
    const reveal = t.item.flatMap((s) => s.audio).find((c) => c.name === "Answer reveal");
    expect(reveal?.source.path).toBe("sounds/transitions/whoosh.wav");
    expect(t.outro.flatMap((s) => s.audio)).toEqual([]);
    expect(t.music).toEqual([]);
  });

  it("keeps the design's own flag, countdown and answer length when the spec leaves them out", () => {
    const { spec } = parseSpec(JSON.stringify({ videos: [{ name: "v", entries: [{ word: "x" }] }] }), templates, assets);
    const base = structuredClone(templates[0]!);
    const t = buildJob(spec!, spec!.videos[0]!, templates, base, assets).template;
    expect(t.item[1]!.durationMs).toBe(1500);
    expect(JSON.stringify(t)).toContain("flags/us.png");
    expect(fileNameFor(spec!, spec!.videos[0]!, 0, "Quiz {n}")).toBe("Quiz 1");
  });

  it("lists the available sound names in the AI instructions", () => {
    expect(aiPrompt(sampleSpec(templates[0]!, [{ word: "x" }]), assets)).toContain("whoosh-1.wav");
  });
});
