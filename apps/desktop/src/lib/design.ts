/**
 * Config-driven access to a template. The settings panels never touch scenes,
 * layers or timelines directly: they read and write *roles* ("Title", "Photo",
 * "Timer", …) through the helpers below. Every template that names its
 * elements with these roles works with every panel, so new templates need no
 * UI changes.
 *
 * All mutators operate on a mutable draft (the store wraps them in immer).
 */
import type { Animation } from "../types/generated/Animation";
import type { AudioClip } from "../types/generated/AudioClip";
import type { Element } from "../types/generated/Element";
import type { Fill } from "../types/generated/Fill";
import type { Scene } from "../types/generated/Scene";
import type { Template } from "../types/generated/Template";
import type { TextProps } from "../types/generated/TextProps";
import type { AssetRef } from "../types/generated/AssetRef";
import type { TimerPreset } from "../types/generated/TimerPreset";

export const HEADING_ROLES = ["Title", "Word", "Headline"];
export const BODY_ROLES = ["Pronunciation", "Definition", "Subline"];
export const TEXT_ROLES = [...HEADING_ROLES, ...BODY_ROLES, "Badge", "Label", "Call to action"];
export const TIMER_START_MS = 300;

export const scenesOf = (t: Template): Scene[] => [...t.intro, ...t.item, ...t.outro];
export const elementsNamed = (t: Template, ...names: string[]): Element[] =>
  scenesOf(t).flatMap((s) => s.elements.filter((e) => names.includes(e.name)));
export const first = (t: Template, ...names: string[]) => elementsNamed(t, ...names)[0];

export const textOf = (e: Element | undefined): TextProps | undefined =>
  e && e.content.type === "text" ? e.content : undefined;

/** Applies `fn` to the text content of every element with one of `names`. */
export function eachText(t: Template, names: string[], fn: (text: TextProps, el: Element) => void) {
  for (const el of elementsNamed(t, ...names)) if (el.content.type === "text") fn(el.content, el);
}

export function eachTimer(t: Template, fn: (timer: Extract<Element["content"], { type: "timer" }>, el: Element) => void) {
  for (const el of elementsNamed(t, "Timer")) if (el.content.type === "timer") fn(el.content, el);
}

export function eachImage(t: Template, fn: (image: Extract<Element["content"], { type: "image" }>, el: Element) => void) {
  for (const el of elementsNamed(t, "Photo")) if (el.content.type === "image") fn(el.content, el);
}

// ─── Colors ──────────────────────────────────────────────────────────────────

/** `#rrggbb` part of a `#rrggbb[aa]` color, for native color inputs. */
export const rgb = (c: string) => c.slice(0, 7);
/** Replaces the RGB part but keeps the alpha of `old`. */
export const withAlphaOf = (next: string, old: string) => (old.length === 9 ? next + old.slice(7) : next);

// ─── Backgrounds ─────────────────────────────────────────────────────────────

export type BackgroundMode = "solid" | "gradient" | "image";

export function backgroundMode(t: Template): BackgroundMode {
  const bg = t.item[0]?.background;
  if (!bg) return "solid";
  if (bg.image) return "image";
  return bg.fill.type === "solid" ? "solid" : "gradient";
}

export function backgroundColors(t: Template): { a: string; b: string; angle: number } {
  const fill = t.item[0]?.background.fill;
  if (fill?.type === "solid") return { a: fill.color, b: fill.color, angle: 160 };
  if (fill) {
    const stops = fill.stops;
    return { a: stops[0]?.color ?? "#ffffff", b: stops[stops.length - 1]?.color ?? "#ffffff", angle: fill.type === "linearGradient" ? fill.angle : 160 };
  }
  return { a: "#ffffff", b: "#ffffff", angle: 160 };
}

export function setBackgroundFill(t: Template, fill: Fill) {
  for (const s of scenesOf(t)) s.background.fill = fill;
  if (fill.type === "solid") t.theme.background = fill.color;
}

export function gradient(a: string, b: string, angle: number): Fill {
  return { type: "linearGradient", angle, stops: [{ offset: 0, color: a }, { offset: 1, color: b }] };
}

export function setBackgroundImage(t: Template, source: AssetRef | null) {
  for (const s of scenesOf(t)) {
    if (!source) delete s.background.image;
    else s.background.image = { source, fit: "cover", opacity: s.background.image?.opacity ?? 1, blur: s.background.image?.blur ?? 0 };
  }
}

// ─── Images ──────────────────────────────────────────────────────────────────

/** Zoom 1 = whole picture; position 0..1 picks which part stays visible. */
export function setImageFraming(t: Template, zoom: number, px: number, py: number) {
  const size = 1 / Math.max(1, zoom);
  eachImage(t, (img) => {
    img.crop = { x: (1 - size) * px, y: (1 - size) * py, width: size, height: size };
  });
}

export function imageFraming(t: Template): { zoom: number; px: number; py: number } {
  const c = first(t, "Photo");
  const crop = c && c.content.type === "image" ? c.content.crop : { x: 0, y: 0, width: 1, height: 1 };
  const free = 1 - crop.width;
  return { zoom: 1 / Math.max(0.01, crop.width), px: free > 1e-6 ? crop.x / free : 0.5, py: 1 - crop.height > 1e-6 ? crop.y / (1 - crop.height) : 0.5 };
}

/** Moves / scales the photo together with its card, relative to the current state. */
export function movePhoto(t: Template, dx: number, dy: number) {
  for (const el of elementsNamed(t, "Photo", "Photo card")) {
    el.transform.x += dx;
    el.transform.y += dy;
  }
}

export function setPhotoScale(t: Template, scale: number) {
  for (const el of elementsNamed(t, "Photo", "Photo card")) el.transform.scale = scale;
}

// ─── Typography ──────────────────────────────────────────────────────────────

/** Switches all free-standing text (not text on a colored pill) between white and dark. */
export function setTextTone(t: Template, tone: "light" | "dark") {
  const color = tone === "light" ? "#FFFFFF" : "#1B1B1F";
  eachText(t, TEXT_ROLES, (x) => {
    if (!x.background) x.style.color = withAlphaOf(color, x.style.color);
  });
  t.theme.text = color;
}

export function textTone(t: Template): "light" | "dark" | "custom" {
  const c = textOf(first(t, "Title"))?.style.color.slice(0, 7).toUpperCase();
  return c === "#FFFFFF" ? "light" : c === "#1B1B1F" ? "dark" : "custom";
}

export function setHeadingFont(t: Template, family: string, weight: number) {
  t.theme.headingFont = { ...t.theme.headingFont, family, weight };
  eachText(t, HEADING_ROLES, (x) => (x.style.font = { ...x.style.font, family, weight }));
}

export function setBodyFont(t: Template, family: string, weight: number) {
  t.theme.bodyFont = { ...t.theme.bodyFont, family, weight };
  eachText(t, BODY_ROLES, (x) => (x.style.font = { ...x.style.font, family, weight }));
}

export function setRoleColor(t: Template, roles: string[], color: string) {
  eachText(t, roles, (x) => (x.style.color = color));
}

// ─── Animation ───────────────────────────────────────────────────────────────

export type EntranceStyle = "none" | "fade" | "zoom" | "pop" | "slide";

const anim = (kind: Animation["kind"], delayMs: number, durationMs: number, easing: Animation["easing"] = "easeOut"): Animation => ({
  kind,
  anchor: "start",
  delayMs,
  durationMs,
  easing,
});

export function entranceAnimations(style: EntranceStyle, delay: number, duration: number): Animation[] {
  switch (style) {
    case "none":
      return [];
    case "fade":
      return [anim({ type: "fadeIn" }, delay, duration)];
    case "zoom":
      return [anim({ type: "scaleIn", from: 0.85 }, delay, duration), anim({ type: "fadeIn" }, delay, duration)];
    case "pop":
      return [anim({ type: "pop" }, delay, duration, "backOut")];
    case "slide":
      return [anim({ type: "slideIn", direction: "up", distance: 60 }, delay, duration), anim({ type: "fadeIn" }, delay, duration)];
  }
}

const isAnimatable = (e: Element) => e.content.type !== "shape" || e.name === "Photo card";

export function detectEntrance(t: Template): { style: EntranceStyle; durationMs: number; staggerMs: number } {
  const els = scenesOf(t).flatMap((s) => s.elements).filter(isAnimatable);
  const a = (els.find((e) => e.name === "Title") ?? els.find((e) => e.animations.length))?.animations ?? [];
  const k = a.map((x) => x.kind.type);
  const style: EntranceStyle = k.includes("pop") ? "pop" : k.includes("slideIn") ? "slide" : k.includes("scaleIn") ? "zoom" : k.includes("fadeIn") ? "fade" : "none";
  const delays = (t.item[1] ?? t.item[0]).elements.filter(isAnimatable).map((e) => e.animations[0]?.delayMs ?? 0).filter((d) => d > 0);
  const staggerMs = delays.length > 1 ? Math.round((Math.max(...delays) - Math.min(...delays)) / (delays.length - 1) / 50) * 50 : 150;
  return { style, durationMs: a[0]?.durationMs ?? 500, staggerMs };
}

/** Rebuilds every entrance animation: one preset, one speed, staggered in reading order. */
export function setEntrance(t: Template, style: EntranceStyle, durationMs: number, staggerMs: number) {
  for (const scene of scenesOf(t)) {
    let i = 0;
    for (const el of scene.elements) {
      if (!isAnimatable(el)) continue;
      const timed = el.content.type === "timer" ? TIMER_START_MS : 0;
      const delay = i === 0 && el.name !== "Timer" ? 0 : timed || 100 + i * staggerMs;
      // Ambient motion (slow zoom, pulses, spin) belongs to the design, not to the entrance.
      const ambient = el.animations.filter((a) => ["zoom", "pulse", "rotate"].includes(a.kind.type));
      el.animations = [...entranceAnimations(style, el.name === "Timer" ? 0 : delay, durationMs), ...ambient];
      if (el.name !== "Photo card") i += 1;
    }
  }
}

// ─── Timer ───────────────────────────────────────────────────────────────────

export function setCountdown(t: Template, seconds: number) {
  const ms = Math.round(seconds * 1000);
  eachTimer(t, (timer) => (timer.countdownMs = ms));
  for (const scene of t.item) {
    const timer = scene.elements.find((e) => e.content.type === "timer");
    if (timer) scene.durationMs = Math.max(scene.durationMs, (timer.timing.startMs ?? TIMER_START_MS) + ms + 700);
  }
}

/** Box of each timer style at 1080 px on the short side: bars and the digital clock are wide, the rest square. */
const TIMER_BOX: Record<TimerPreset, [number, number]> = {
  progressRing: [324, 324],
  minimalCircle: [324, 324],
  bigNumber: [324, 324],
  progressBar: [640, 72],
  radial: [324, 324],
  digital: [380, 140],
  segmented: [324, 324],
};
const TIMER_FONT: Partial<Record<TimerPreset, number>> = { progressBar: 0.62, digital: 0.62, bigNumber: 0.6 };

/** Whether the Thickness setting changes how this timer looks. */
export const timerUsesThickness = (p: TimerPreset) => p === "progressRing" || p === "minimalCircle" || p === "segmented";

/**
 * Switches the timer style. The timer's box takes the new style's proportions around the same center
 * (a progress bar drawn into a square box would turn into a blob), and styles that need a panel get one.
 */
export function setTimerPreset(t: Template, preset: TimerPreset) {
  const k = Math.min(t.canvas.width, t.canvas.height) / 1080;
  const [bw, bh] = TIMER_BOX[preset];
  for (const el of elementsNamed(t, "Timer")) {
    if (el.content.type !== "timer") continue;
    const cx = el.transform.x + el.transform.width / 2;
    const cy = el.transform.y + el.transform.height / 2;
    // Keep a custom size for the same box shape, otherwise use the style's own.
    el.transform.width = bw * k;
    el.transform.height = bh * k;
    el.transform.x = cx - el.transform.width / 2;
    el.transform.y = cy - el.transform.height / 2;
    const st = el.content.style;
    el.content.preset = preset;
    st.fontScale = TIMER_FONT[preset] ?? 0.42;
    if (preset === "digital" && !st.background) {
      st.background = { type: "solid", color: "#1B2A4A" };
      st.textColor = "#FFFFFF";
    }
    if (preset === "bigNumber" && !st.background) st.background = { type: "solid", color: t.theme.accent };
  }
}

/** Height of a progress bar timer in px at 1080 on the short side. */
export function setTimerBarHeight(t: Template, height: number) {
  const k = Math.min(t.canvas.width, t.canvas.height) / 1080;
  for (const el of elementsNamed(t, "Timer")) {
    const cy = el.transform.y + el.transform.height / 2;
    el.transform.height = height * k;
    el.transform.y = cy - el.transform.height / 2;
  }
}

// ─── Audio ───────────────────────────────────────────────────────────────────

export function newClip(name: string, source: AssetRef, volume: number, extra: Partial<AudioClip> = {}): AudioClip {
  return {
    id: crypto.randomUUID().replace(/-/g, "").slice(0, 16),
    name,
    source,
    startMs: 0,
    trimStartMs: 0,
    volume,
    fadeInMs: 0,
    fadeOutMs: 0,
    loop: false,
    muted: false,
    ...extra,
  };
}

export const revealClip = (t: Template): AudioClip | undefined => t.item.flatMap((s) => s.audio).find((c) => c.name === "Answer reveal");

export function setRevealSound(t: Template, source: AssetRef | null, volume: number) {
  for (const scene of t.item) {
    if (!scene.elements.some((e) => e.name === "Word")) continue;
    scene.audio = scene.audio.filter((c) => c.name !== "Answer reveal");
    if (source) scene.audio.push(newClip("Answer reveal", source, volume, { startMs: 120 }));
  }
}

/** Sound that plays when the closing screen appears. */
export const closingClip = (t: Template): AudioClip | undefined => t.outro.flatMap((s) => s.audio)[0];

export function setClosingSound(t: Template, source: AssetRef | null, volume: number) {
  for (const scene of t.outro) {
    scene.audio = source ? [newClip("Closing sound", source, volume, { startMs: 0 })] : [];
  }
}

export function setMusic(t: Template, source: AssetRef | null, volume: number) {
  t.music = source ? [newClip("Background music", source, volume, { fadeInMs: 600, fadeOutMs: 1200, loop: true })] : [];
}

// ─── Layout ──────────────────────────────────────────────────────────────────

/** Space between the word and the pronunciation line. */
export function answerGap(t: Template): number {
  const w = first(t, "Word");
  const p = first(t, "Pronunciation");
  return w && p ? Math.round(p.transform.y - (w.transform.y + w.transform.height)) : 40;
}

export function setAnswerGap(t: Template, gap: number) {
  const w = first(t, "Word");
  const p = first(t, "Pronunciation");
  if (!w || !p) return;
  const delta = w.transform.y + w.transform.height + gap - p.transform.y;
  for (const el of elementsNamed(t, "Pronunciation", "Definition")) el.transform.y += delta;
}

export const DECORATION_NAMES = ["Accent circle", "Teal circle", "Confetti", "Cloud", "Petal", "Underline", "Divider"];

export function setVisible(t: Template, names: string[], visible: boolean) {
  for (const el of elementsNamed(t, ...names)) el.visible = visible;
}

export function isVisible(t: Template, ...names: string[]): boolean {
  const els = elementsNamed(t, ...names);
  return els.length === 0 ? false : els.some((e) => e.visible);
}

export const hasRole = (t: Template, ...names: string[]) => elementsNamed(t, ...names).length > 0;

// ─── Timeline helpers (preview only) ────────────────────────────────────────

const sum = (scenes: Scene[]) => scenes.reduce((n, s) => n + s.durationMs, 0);

/** Length of the whole video with `count` question/answer pairs. */
export function totalDurationMs(t: Template, count = 1): number {
  return sum(t.intro) + sum(t.item) * Math.max(1, count) + sum(t.outro);
}

/** Start of the `index`-th question (or its answer) on the video timeline. */
export function sceneStartMs(t: Template, kind: "question" | "answer", index = 0): number {
  const start = sum(t.intro) + sum(t.item) * index;
  return kind === "question" ? start : start + (t.item[0]?.durationMs ?? 0);
}

/** How long the answer stays on screen, in seconds. */
export const answerSeconds = (t: Template): number => (t.item[1]?.durationMs ?? 1500) / 1000;

export function setAnswerSeconds(t: Template, seconds: number) {
  if (t.item[1]) t.item[1].durationMs = Math.round(seconds * 1000);
}

/** A time where animations have settled, used while editing. */
export function settledTime(t: Template, kind: "question" | "answer", index = 0): number {
  const scene = kind === "question" ? t.item[0] : t.item[1] ?? t.item[0];
  const room = Math.max(100, (scene?.durationMs ?? 2000) - 60);
  return sceneStartMs(t, kind, index) + Math.min(room, kind === "question" ? 1800 : 1300);
}

// ─── Language flag ───────────────────────────────────────────────────────────

export const LANGUAGES = [
  { code: "us", name: "English" },
  { code: "es", name: "Spanish" },
  { code: "fr", name: "French" },
  { code: "de", name: "German" },
  { code: "it", name: "Italian" },
  { code: "br", name: "Portuguese" },
  { code: "ru", name: "Russian" },
  { code: "jp", name: "Japanese" },
  { code: "kr", name: "Korean" },
  { code: "cn", name: "Chinese" },
];

const ALIASES: Record<string, string> = { en: "us", gb: "us", uk: "us", pt: "br", ja: "jp", ko: "kr", zh: "cn" };

/** Accepts a flag code ("de"), an alias ("en") or a language name ("German"); undefined if unknown. */
export function languageCode(input: string): string | undefined {
  const k = input.trim().toLowerCase();
  const byName = LANGUAGES.find((l) => l.name.toLowerCase() === k)?.code;
  const code = byName ?? ALIASES[k] ?? k;
  return LANGUAGES.some((l) => l.code === code) ? code : undefined;
}

export function currentFlag(t: Template): string {
  const el = first(t, "Flag");
  return (el?.content.type === "image" && el.content.source?.path.match(/flags\/(\w+)\.png/)?.[1]) || "us";
}

export function setFlag(t: Template, code: string) {
  for (const e of elementsNamed(t, "Flag")) if (e.content.type === "image") e.content.source = { scope: "builtin", path: `flags/${code}.png` };
}
