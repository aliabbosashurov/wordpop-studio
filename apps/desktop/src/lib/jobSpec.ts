/**
 * The "From JSON" job format: one spec describes a template, a language flag,
 * optional text overrides and any number of videos with their questions.
 * Pure functions only, so the format is easy to test.
 */
import type { Template } from "../types/generated/Template";
import * as D from "./design";
import type { Row } from "./ipc";

export interface JobEntry {
  word: string;
  pronunciation?: string;
  /** Absolute path to a photo. */
  image?: string;
  removeBackground?: boolean;
  /** "fill" covers the whole photo box (may crop), "fit" shows the whole picture. Overrides the spec's `fit`. */
  fit?: ImageFit;
}

export type ImageFit = "fill" | "fit" | "stretch";
export const IMAGE_FITS: ImageFit[] = ["fill", "fit", "stretch"];

export interface JobVideo {
  name: string;
  flag?: string;
  entries: JobEntry[];
}

export interface JobSpec {
  template?: string;
  flag?: string;
  title?: string;
  countdownSeconds?: number;
  /** How long the answer stays on screen. */
  answerSeconds?: number;
  music?: string;
  musicVolume?: number;
  closing?: { headline?: string; callToAction?: string };
  /** Default for every photo that has no `fit` of its own. */
  fit?: ImageFit;
  /** Folder for the finished videos; empty uses the app's export folder. */
  outputDir?: string;
  /** File name pattern without extension. `{project}`, `{n}` and `{date}` are replaced. */
  fileName?: string;
  videos: JobVideo[];
}

const textOf = (t: Template, ...names: string[]) => D.textOf(D.first(t, ...names))?.content;

/** A complete spec holding the current design's real values, ready to edit. */
export function sampleSpec(t: Template, rows: Row[]): JobSpec {
  const music = t.music[0];
  const entries: JobEntry[] = rows.map((r) => ({
    word: r.word ?? "",
    pronunciation: r.pronunciation ?? "",
    image: r.image ?? "",
    removeBackground: r.remove_bg === "1",
    fit: (r.fit as ImageFit | undefined) ?? "fill",
  }));
  if (entries.length < 2) entries.push({ word: "Apple", pronunciation: "/ˈæp.əl/", image: "", removeBackground: false, fit: "fill" });
  const timer = D.first(t, "Timer");
  const flag = D.currentFlag(t);
  return {
    template: t.name,
    flag,
    title: textOf(t, "Title") ?? "What is this called?",
    countdownSeconds: timer?.content.type === "timer" ? timer.content.countdownMs / 1000 : 3,
    answerSeconds: D.answerSeconds(t),
    music: music?.source.scope === "absolute" ? music.source.path : "",
    musicVolume: music?.volume ?? 0.35,
    closing: { headline: textOf(t, "Headline") ?? "", callToAction: textOf(t, "Call to action", "Subline") ?? "" },
    outputDir: "",
    fileName: "{name}",
    videos: [{ name: "Video 1", flag, entries }],
  };
}

export interface Parsed {
  spec?: JobSpec;
  errors: string[];
}

const isObj = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null && !Array.isArray(v);

/** Parses and validates pasted JSON. Collects every problem instead of stopping at the first. */
export function parseSpec(text: string, templates: Template[]): Parsed {
  let raw: unknown;
  try {
    raw = JSON.parse(text);
  } catch (e) {
    return { errors: [`Not valid JSON: ${(e as Error).message}`] };
  }
  if (!isObj(raw)) return { errors: ["The JSON must be an object like { \"videos\": [ … ] }."] };
  const errors: string[] = [];
  const spec = raw as unknown as JobSpec;
  if (typeof spec.template === "string" && spec.template.trim() && !findTemplate(templates, spec.template)) {
    errors.push(`Unknown template “${spec.template}”. Available: ${templates.map((t) => t.name).join(", ")}.`);
  }
  if (spec.flag !== undefined && !D.languageCode(String(spec.flag))) errors.push(`Unknown flag “${spec.flag}”. Use one of: ${D.LANGUAGES.map((l) => l.code).join(", ")}.`);
  if (spec.countdownSeconds !== undefined && !(typeof spec.countdownSeconds === "number" && spec.countdownSeconds >= 1 && spec.countdownSeconds <= 15)) {
    errors.push("countdownSeconds must be a number from 1 to 15.");
  }
  if (spec.answerSeconds !== undefined && !(typeof spec.answerSeconds === "number" && spec.answerSeconds >= 0.5 && spec.answerSeconds <= 10)) {
    errors.push("answerSeconds must be a number from 0.5 to 10.");
  }
  if (spec.fit !== undefined && !IMAGE_FITS.includes(spec.fit)) errors.push(`fit must be one of: ${IMAGE_FITS.join(", ")}.`);
  if (!Array.isArray(spec.videos) || spec.videos.length === 0) {
    errors.push("videos must be a list with at least one video.");
    return { errors };
  }
  spec.videos.forEach((v, i) => {
    const at = `videos[${i}]`;
    if (!isObj(v)) return errors.push(`${at} must be an object.`);
    if (v.flag !== undefined && !D.languageCode(String(v.flag))) errors.push(`${at}.flag “${v.flag}” is unknown.`);
    if (!Array.isArray(v.entries) || v.entries.length === 0) return errors.push(`${at}.entries needs at least one question.`);
    (v.entries as unknown[]).forEach((e, j) => {
      if (!isObj(e) || typeof e.word !== "string" || !e.word.trim()) errors.push(`${at}.entries[${j}] needs a "word".`);
      else if (e.fit !== undefined && !IMAGE_FITS.includes(e.fit as ImageFit)) errors.push(`${at}.entries[${j}].fit must be one of: ${IMAGE_FITS.join(", ")}.`);
    });
  });
  return { spec: errors.length ? undefined : spec, errors };
}

export function findTemplate(templates: Template[], wanted: string): Template | undefined {
  const k = wanted.trim().toLowerCase();
  return templates.find((t) => t.id === wanted.trim()) ?? templates.find((t) => t.name.toLowerCase() === k);
}

export function rowsOf(video: JobVideo, defaultFit?: ImageFit): Row[] {
  return video.entries.map((e) => {
    const r: Row = { word: e.word.trim(), pronunciation: (e.pronunciation ?? "").trim() };
    if (e.image?.trim()) {
      r.image = e.image.trim();
      if (e.removeBackground) r.remove_bg = "1";
      const fit = e.fit ?? defaultFit;
      if (fit) r.fit = fit;
    }
    return r;
  });
}

/** The design and questions for one video of the spec. */
export function buildJob(spec: JobSpec, video: JobVideo, templates: Template[], fallback: Template): { template: Template; rows: Row[] } {
  const t = structuredClone(spec.template?.trim() ? (findTemplate(templates, spec.template) ?? fallback) : fallback);
  if (spec.title !== undefined) D.eachText(t, ["Title"], (x) => (x.content = spec.title!));
  if (spec.closing?.headline) D.eachText(t, ["Headline"], (x) => (x.content = spec.closing!.headline!));
  if (spec.closing?.callToAction) D.eachText(t, ["Call to action", "Subline"], (x) => (x.content = spec.closing!.callToAction!));
  if (spec.countdownSeconds !== undefined) D.setCountdown(t, spec.countdownSeconds);
  if (spec.answerSeconds !== undefined) D.setAnswerSeconds(t, spec.answerSeconds);
  if (spec.music?.trim()) D.setMusic(t, { scope: "absolute", path: spec.music.trim() }, spec.musicVolume ?? 0.35);
  const flag = D.languageCode(video.flag ?? spec.flag ?? "us");
  if (flag) D.setFlag(t, flag);
  return { template: t, rows: rowsOf(video, spec.fit) };
}

/** File name pattern for one video: `{name}` is the video's name, `{n}` its number. Undefined lets the app name it. */
export function fileNameFor(spec: JobSpec, video: JobVideo, index: number, fallback = ""): string | undefined {
  let p = (spec.fileName ?? "").trim() || fallback.trim() || "{name}";
  if (spec.videos.length > 1 && !/\{(name|n|project)\}/.test(p)) p += " {n}";
  p = p.replace(/\{name\}/g, video.name || `Video ${index + 1}`).replace(/\{n\}/g, String(index + 1));
  return p.trim() || undefined;
}

/** Every image path mentioned in the spec (for existence checks). */
export function imagePaths(spec: JobSpec): string[] {
  return [...new Set(spec.videos.flatMap((v) => v.entries.map((e) => e.image?.trim() ?? "")).filter(Boolean))];
}

/** Instructions to paste into an AI chat so it replies with a valid spec. */
export function aiPrompt(sample: JobSpec): string {
  return `Create JSON for WordPop Studio (vertical vocabulary quiz videos). Reply with ONLY the JSON, no explanation.

Rules:
- "videos": one object per video. Each has a unique "name" and "entries" (1 or more questions, played in order; a counter 1/3, 2/3, 3/3 is shown when there are several).
- Each entry: "word" (required), "pronunciation" (IPA text, optional), "image" (absolute file path to a jpg/png/webp — use the paths I give you, otherwise leave ""), "removeBackground" (true to cut the main object out of the photo, false for PNGs that are already transparent), "fit" (how that answer's photo fills its box: "fill" covers the box and may crop the edges, "fit" shows the whole picture with space around it, "stretch" distorts it to the box).
- "flag": language of the vocabulary shown as a flag: ${D.LANGUAGES.map((l) => `${l.code} (${l.name})`).join(", ")}. Default "us".
- "template": one of the template names I use. "countdownSeconds" is the countdown length and "answerSeconds" is how long the answer stays on screen (0.5 to 10 in steps of 0.1, default 1.5). "outputDir" is the folder for the videos and "fileName" the file name pattern without extension ({name} = the video's name, {n} = its number, {project} = its first word, {date}); leave them as in the sample unless I ask. Keep the other top-level fields (title, music, closing) as in the sample unless I ask otherwise.

Sample:
${JSON.stringify(sample, null, 2)}
`;
}
