/**
 * The "From JSON" job format: one spec describes a template, a language flag,
 * optional text overrides and any number of videos with their questions.
 * Pure functions only, so the format is easy to test.
 */
import type { AssetEntry } from "../types/generated/AssetEntry";
import type { AssetRef } from "../types/generated/AssetRef";
import type { Template } from "../types/generated/Template";
import * as D from "./design";
import { FORMATS, formatOf, parseFormat, type VideoFormat } from "./format";
import { absRef, baseName, refOf } from "./files";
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
  /** Overrides the spec's `format` for this video. */
  format?: string;
  entries: JobEntry[];
}

export interface JobSpec {
  template?: string;
  /** Video shape: "9x16" (vertical) or "16x9" (horizontal). Defaults to the app's current shape. */
  format?: string;
  flag?: string;
  title?: string;
  countdownSeconds?: number;
  /** How long the answer stays on screen. */
  answerSeconds?: number;
  /** Background music, by file name (`calm-loop.mp3`) or absolute path. */
  music?: string;
  musicVolume?: number;
  /** Sound effects, by file name (`whoosh-1.wav`) or absolute path. Leave out (or "") to keep the template's own; "none" for silence. */
  tickSound?: string;
  timeUpSound?: string;
  revealSound?: string;
  closingSound?: string;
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

// ─── Sounds, by name ─────────────────────────────────────────────────────────

/** The sound and music files the app knows (bundled and the user's library). */
const playable = (assets: AssetEntry[]) => assets.filter((a) => (a.kind === "sound" || a.kind === "music") && a.status.type === "ok");
const stem = (name: string) => name.replace(/\.[a-z0-9]+$/i, "");

/** Looks a sound up by file name ("whoosh-1.wav", the extension is optional, case is ignored) or display name. The user's library wins over the bundled sounds. */
export function findSound(assets: AssetEntry[], wanted: string): AssetEntry | undefined {
  const w = wanted.trim().toLowerCase();
  const all = playable(assets).sort((a, b) => Number(b.scope === "library") - Number(a.scope === "library"));
  return (
    all.find((a) => a.fileName.toLowerCase() === w) ??
    all.find((a) => stem(a.fileName).toLowerCase() === stem(w)) ??
    all.find((a) => a.displayName.toLowerCase() === w)
  );
}

/** What a sound field of the spec asks for: nothing (`undefined`, keep the template's), silence (`null`), or a file. */
export function soundRef(assets: AssetEntry[], wanted: string | undefined): AssetRef | null | undefined {
  const w = wanted?.trim();
  if (!w) return undefined;
  if (w.toLowerCase() === "none") return null;
  if (w.startsWith("/")) return absRef(w);
  const found = findSound(assets, w);
  return found ? refOf(found) : undefined;
}

const SOUND_FIELDS = ["music", "tickSound", "timeUpSound", "revealSound", "closingSound"] as const;

/** The name a sound is written as in the spec. */
const soundName = (r?: AssetRef) => (r ? (r.scope === "absolute" ? r.path : baseName(r.path)) : "");

function soundProblems(spec: JobSpec, assets: AssetEntry[]): string[] {
  if (assets.length === 0) return [];
  const errors: string[] = [];
  for (const field of SOUND_FIELDS) {
    const v = spec[field];
    if (v === undefined) continue;
    if (typeof v !== "string") {
      errors.push(`${field} must be a file name like "whoosh-1.wav".`);
      continue;
    }
    const w = v.trim();
    if (!w || w.toLowerCase() === "none" || w.startsWith("/") || findSound(assets, w)) continue;
    const near = playable(assets).filter((a) => stem(a.fileName).toLowerCase().includes(stem(w).toLowerCase()) || stem(w).toLowerCase().includes(stem(a.fileName).toLowerCase())).map((a) => a.fileName);
    errors.push(`Unknown sound “${w}” in ${field}.${near.length ? ` Did you mean ${near.slice(0, 5).join(", ")}?` : " Use the file name of a sound in the library, for example “whoosh-1.wav”."}`);
  }
  return errors;
}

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
  const timerSounds = timer?.content.type === "timer" ? timer.content.sounds : undefined;
  const flag = D.currentFlag(t);
  return {
    template: t.name,
    format: FORMATS[formatOf(t)].code,
    flag,
    title: textOf(t, "Title") ?? "What is this called?",
    countdownSeconds: timer?.content.type === "timer" ? timer.content.countdownMs / 1000 : 3,
    answerSeconds: D.answerSeconds(t),
    music: soundName(music?.source),
    musicVolume: music?.volume ?? 0.35,
    tickSound: soundName(timerSounds?.tick),
    timeUpSound: soundName(timerSounds?.finish),
    revealSound: soundName(D.revealClip(t)?.source),
    closingSound: soundName(D.closingClip(t)?.source),
    closing: { headline: textOf(t, "Headline") ?? "", callToAction: textOf(t, "Call to action", "Subline") ?? "" },
    outputDir: "",
    fileName: "",
    videos: [{ name: "Video 1", flag, entries }],
  };
}

export interface Parsed {
  spec?: JobSpec;
  errors: string[];
}

const isObj = (v: unknown): v is Record<string, unknown> => typeof v === "object" && v !== null && !Array.isArray(v);

/** Parses and validates pasted JSON. Collects every problem instead of stopping at the first. */
export function parseSpec(text: string, templates: Template[], assets: AssetEntry[] = []): Parsed {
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
  if (spec.format !== undefined && !parseFormat(spec.format)) errors.push(`Unknown format “${spec.format}”. Use "9x16" or "16x9".`);
  if (spec.flag !== undefined && !D.languageCode(String(spec.flag))) errors.push(`Unknown flag “${spec.flag}”. Use one of: ${D.LANGUAGES.map((l) => l.code).join(", ")}.`);
  if (spec.countdownSeconds !== undefined && !(typeof spec.countdownSeconds === "number" && spec.countdownSeconds >= 1 && spec.countdownSeconds <= 15)) {
    errors.push("countdownSeconds must be a number from 1 to 15.");
  }
  if (spec.answerSeconds !== undefined && !(typeof spec.answerSeconds === "number" && spec.answerSeconds >= 0.5 && spec.answerSeconds <= 10)) {
    errors.push("answerSeconds must be a number from 0.5 to 10.");
  }
  if (spec.fit !== undefined && !IMAGE_FITS.includes(spec.fit)) errors.push(`fit must be one of: ${IMAGE_FITS.join(", ")}.`);
  errors.push(...soundProblems(spec, assets));
  if (!Array.isArray(spec.videos) || spec.videos.length === 0) {
    errors.push("videos must be a list with at least one video.");
    return { errors };
  }
  spec.videos.forEach((v, i) => {
    const at = `videos[${i}]`;
    if (!isObj(v)) return errors.push(`${at} must be an object.`);
    if (v.flag !== undefined && !D.languageCode(String(v.flag))) errors.push(`${at}.flag “${v.flag}” is unknown.`);
    if (v.format !== undefined && !parseFormat(v.format)) errors.push(`${at}.format “${v.format}” is unknown. Use "9x16" or "16x9".`);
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

/** The shape of one video: its own `format`, else the spec's, else that of the design being edited. */
export function formatFor(spec: JobSpec, video: JobVideo, fallback: Template): VideoFormat {
  return parseFormat(video.format) ?? parseFormat(spec.format) ?? formatOf(fallback);
}

/**
 * The design and questions for one video of the spec. The template is not laid out for the format
 * yet (that needs the Rust layout engine, `fit_templates`): `format` says what to fit it to.
 */
export function buildJob(spec: JobSpec, video: JobVideo, templates: Template[], fallback: Template, assets: AssetEntry[] = []): { template: Template; rows: Row[]; format: VideoFormat } {
  const t = structuredClone(spec.template?.trim() ? (findTemplate(templates, spec.template) ?? fallback) : fallback);
  if (spec.title !== undefined) D.eachText(t, ["Title"], (x) => (x.content = spec.title!));
  if (spec.closing?.headline) D.eachText(t, ["Headline"], (x) => (x.content = spec.closing!.headline!));
  if (spec.closing?.callToAction) D.eachText(t, ["Call to action", "Subline"], (x) => (x.content = spec.closing!.callToAction!));
  if (spec.countdownSeconds !== undefined) D.setCountdown(t, spec.countdownSeconds);
  if (spec.answerSeconds !== undefined) D.setAnswerSeconds(t, spec.answerSeconds);
  // Anything the spec leaves out keeps the design's own value.
  const music = soundRef(assets, spec.music);
  if (music !== undefined) D.setMusic(t, music, spec.musicVolume ?? t.music[0]?.volume ?? 0.35);
  else if (spec.musicVolume !== undefined && t.music[0]) t.music[0].volume = spec.musicVolume;
  const tick = soundRef(assets, spec.tickSound);
  if (tick !== undefined) D.eachTimer(t, (x) => (x.sounds.tick = tick ?? undefined));
  const timeUp = soundRef(assets, spec.timeUpSound);
  if (timeUp !== undefined) D.eachTimer(t, (x) => (x.sounds.finish = timeUp ?? undefined));
  const reveal = soundRef(assets, spec.revealSound);
  if (reveal !== undefined) D.setRevealSound(t, reveal, D.revealClip(t)?.volume ?? 0.8);
  const closing = soundRef(assets, spec.closingSound);
  if (closing !== undefined) D.setClosingSound(t, closing, D.closingClip(t)?.volume ?? 0.7);
  const wanted = video.flag ?? spec.flag;
  const flag = wanted === undefined ? undefined : D.languageCode(wanted);
  if (flag) D.setFlag(t, flag);
  return { template: t, rows: rowsOf(video, spec.fit), format: formatFor(spec, video, fallback) };
}

/** File name pattern for one video: `{name}` is the video's name, `{n}` its number. Undefined lets the app number it (video-001, video-002, …). */
export function fileNameFor(spec: JobSpec, video: JobVideo, index: number, fallback = ""): string | undefined {
  let p = (spec.fileName ?? "").trim() || fallback.trim();
  if (!p) return undefined;
  if (spec.videos.length > 1 && !/\{(name|n|project)\}/.test(p)) p += " {n}";
  p = p.replace(/\{name\}/g, video.name || `Video ${index + 1}`).replace(/\{n\}/g, String(index + 1));
  return p.trim() || undefined;
}

/** Every image path mentioned in the spec (for existence checks). */
export function imagePaths(spec: JobSpec): string[] {
  return [...new Set(spec.videos.flatMap((v) => v.entries.map((e) => e.image?.trim() ?? "")).filter(Boolean))];
}

/** Instructions to paste into an AI chat so it replies with a valid spec. */
export function aiPrompt(sample: JobSpec, assets: AssetEntry[] = []): string {
  const sounds = playable(assets).map((a) => a.fileName).join(", ");
  return `Create JSON for WordPop Studio (vocabulary quiz videos, vertical 9:16 or horizontal 16:9). Reply with ONLY the JSON, no explanation.

Rules:
- "videos": one object per video. Each has a unique "name" and "entries" (1 or more questions, played in order; a counter 1/3, 2/3, 3/3 is shown when there are several).
- Each entry: "word" (required), "pronunciation" (IPA text, optional), "image" (absolute file path to a jpg/png/webp — use the paths I give you, otherwise leave ""), "removeBackground" (true to cut the main object out of the photo, false for PNGs that are already transparent), "fit" (how that answer's photo fills its box: "fill" covers the box and may crop the edges, "fit" shows the whole picture with space around it, "stretch" distorts it to the box).
- "format": the video shape, exactly "9x16" (vertical) or "16x9" (horizontal). The template adapts to it. A video may have its own "format" to override this. Keep the sample's value unless I ask for another shape.
- "flag": language of the vocabulary shown as a flag: ${D.LANGUAGES.map((l) => `${l.code} (${l.name})`).join(", ")}. Default "us".
- "template": one of the template names I use. "countdownSeconds" is the countdown length and "answerSeconds" is how long the answer stays on screen (0.5 to 10 in steps of 0.1, default 1.5). "outputDir" is the folder for the videos and "fileName" the file name pattern without extension ({name} = the video's name, {n} = its number, {project} = its first word, {date}); leave them as in the sample unless I ask. Keep the other top-level fields (title, closing) as in the sample unless I ask otherwise.
- Sounds are chosen by file name, never by path: "music", "tickSound" (countdown tick), "timeUpSound", "revealSound" (the answer appears) and "closingSound". Leave a field out or "" to keep the template's own sound, or write "none" for silence.${sounds ? ` Available file names: ${sounds}.` : ""}
- Any field you leave out uses the app's current value or the user's Settings (for example the output folder).

Sample:
${JSON.stringify(sample, null, 2)}
`;
}

/** Lays a built job's template out for its format. */
export async function fitJob<T extends { template: Template; format: VideoFormat }>(job: T, fit: (templates: Template[], width: number, height: number) => Promise<Template[]>): Promise<T> {
  const f = FORMATS[job.format];
  const [template] = await fit([job.template], f.width, f.height);
  return { ...job, template: template ?? job.template };
}
