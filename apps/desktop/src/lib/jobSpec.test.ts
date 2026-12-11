import { describe, expect, it } from "vitest";
import { aiPrompt, buildJob, fileNameFor, type JobSpec, imagePaths, parseSpec, sampleSpec } from "./jobSpec";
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

  it("names the files", () => {
    const one = { videos: [{ name: "A", entries: [{ word: "x" }] }] } as JobSpec;
    expect(fileNameFor(one, one.videos[0]!, 0)).toBe("A");
    const many = { fileName: "Quiz", videos: [{ name: "A", entries: [] }, { name: "B", entries: [] }] } as JobSpec;
    expect(fileNameFor(many, many.videos[1]!, 1)).toBe("Quiz 2");
    expect(fileNameFor({ ...many, fileName: "{n} - {name}" }, many.videos[1]!, 1)).toBe("2 - B");
  });

  it("writes an AI prompt that embeds the sample", () => {
    expect(aiPrompt(sampleSpec(templates[0]!, [{ word: "Pencil" }]))).toContain('"videos"');
  });
});
