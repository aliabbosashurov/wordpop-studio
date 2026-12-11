import { AlignLeft, Languages, Play, Plus, Square, Trash2, Flag, Clapperboard, Film, ImageIcon, LayoutGrid, Music2, PaintBucket, Timer as TimerIcon, Type, Wand2, CaseSensitive } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import * as D from "../lib/design";
import { playSound, stopSound } from "../lib/audition";
import { api, fileUrl, pickFile, type Row } from "../lib/ipc";
import { useStudio } from "../store";
import type { AssetEntry } from "../types/generated/AssetEntry";
import type { AssetRef } from "../types/generated/AssetRef";
import type { TimerPreset } from "../types/generated/TimerPreset";
import { Advanced, ColorField, Field, FileButton, Section, Segmented, Select, Slider, Text, Toggle } from "./controls";

const IMAGE_EXT = ["png", "jpg", "jpeg", "webp", "tiff"];
const AUDIO_EXT = ["wav", "mp3", "m4a", "aac", "flac", "ogg", "aif", "aiff"];
const WEIGHTS = [400, 500, 600, 700, 800].map((w) => ({ value: w, label: { 400: "Regular", 500: "Medium", 600: "Semibold", 700: "Bold", 800: "Extra Bold" }[w]! }));
const baseName = (p?: string) => (p ? p.split("/").pop() : undefined);
const absRef = (path: string): AssetRef => ({ scope: "absolute", path });
const refOf = (a: AssetEntry): AssetRef => ({ scope: a.scope, path: a.path, contentHash: a.hash });

function useAbs() {
  const info = useStudio((s) => s.info);
  return (a: AssetEntry) => `${a.scope === "builtin" ? info?.paths.builtinAssets : info?.libraryDir}/${a.path}`;
}

export function Panels() {
  const t = useStudio((s) => s.template);
  if (!t) return null;
  return (
    <div>
      <TitleSection />
      <BackgroundSection />
      <TimerSection />
      <AnswerSection />
      <FlagSection />
      <ClosingSection />
      <TypographySection />
      <AudioSection />
      <AnimationSection />
      <LayoutSection />
    </div>
  );
}

// ─── 1 Title ─────────────────────────────────────────────────────────────────

function TitleSection() {
  const { template: t, edit, fonts } = useStudio();
  const title = D.first(t!, "Title");
  const x = D.textOf(title);
  if (!x) return null;
  // Look & feel applies to the question title, the answer word and the closing headline together.
  const set = (fn: (e: NonNullable<ReturnType<typeof D.textOf>>) => void) => edit((d) => D.eachText(d, D.HEADING_ROLES, fn));
  const setSize = (v: number) => {
    const k = v / x.style.size;
    edit((d) => D.eachText(d, D.HEADING_ROLES, (e) => (e.style.size = Math.round(e.style.size * k))));
  };
  return (
    <Section icon={<Type size={16} />} title="Title" summary={x.content} defaultOpen>
      <Field label="Question text">
        <Text value={x.content} multiline onChange={(v) => edit((d) => D.eachText(d, ["Title"], (e) => (e.content = v)))} />
      </Field>
      <Field label="Font">
        <Select value={x.style.font.family} options={fonts.map((f) => ({ value: f, label: f }))} onChange={(v) => set((e) => (e.style.font.family = v))} />
      </Field>
      <Field label="Size">
        <Slider value={x.style.size} min={36} max={160} unit="px" onChange={setSize} />
      </Field>
      <div className="flex items-end justify-between gap-4">
        <Field label="Color">
          <ColorField value={x.style.color} onChange={(v) => set((e) => (e.style.color = v))} />
        </Field>
        <Field label="Alignment">
          <Segmented value={x.style.align} options={[{ value: "left", label: "Left" }, { value: "center", label: "Center" }, { value: "right", label: "Right" }]} onChange={(v) => set((e) => (e.style.align = v))} />
        </Field>
      </div>
      <Advanced>
        <Field label="Weight"><Select value={x.style.font.weight} options={WEIGHTS} onChange={(v) => set((e) => (e.style.font.weight = v))} /></Field>
        <Field label="Line height"><Slider value={x.style.lineHeight} min={0.9} max={1.6} step={0.05} onChange={(v) => set((e) => (e.style.lineHeight = v))} /></Field>
        <Field label="Letter spacing"><Slider value={x.style.letterSpacing} min={-4} max={20} step={0.5} unit="px" onChange={(v) => set((e) => (e.style.letterSpacing = v))} /></Field>
        <Toggle label="Uppercase" checked={x.style.case === "upper"} onChange={(v) => set((e) => (e.style.case = v ? "upper" : "none"))} />
      </Advanced>
    </Section>
  );
}

// ─── 2 Image ─────────────────────────────────────────────────────────────────

function ImageFields() {
  const { template: t, edit, row, active, setRow, assets, notify } = useStudio();
  const [busy, setBusy] = useState(false);
  const abs = useAbs();
  const photo = D.first(t!, "Photo");
  const { zoom, px, py } = D.imageFraming(t!);
  const images = useMemo(() => assets.filter((a) => a.kind === "image" && a.status.type === "ok").slice(0, 12), [assets]);
  if (!photo || photo.content.type !== "image") return null;
  const img = photo.content;
  const upload = async () => {
    const f = await pickFile("Images", IMAGE_EXT);
    if (f) setRow({ image: f });
  };
  const frame = (z: number, x: number, y: number) => edit((d) => D.setImageFraming(d, z, x, y));
  const cut = row.remove_bg === "1";
  // A cut-out is shown whole by default; a regular photo follows the template.
  const fit = (row.fit as "fill" | "fit" | "stretch" | undefined) ?? (cut || img.fit === "contain" ? "fit" : img.fit === "stretch" ? "stretch" : "fill");
  const toggleCut = async (on: boolean) => {
    if (!on) return setRow({ remove_bg: "" });
    if (!row.image) return notify("Add an image first, then remove its background.", "error");
    setBusy(true);
    try {
      await api.removeBackground(row.image);
      setRow({ remove_bg: "1" });
    } catch (e) {
      notify(String(e), "error");
    } finally {
      setBusy(false);
    }
  };
  return (
    <div className="space-y-4 rounded-xl bg-ink-850 p-4 ring-1 ring-line">
      <p className="flex items-center gap-2 text-[12px] text-ink-300"><ImageIcon size={16} className="text-ink-400" /> Photo for question {active + 1}</p>
      <FileButton label="Upload Image…" name={baseName(row.image)} onPick={upload} onClear={() => setRow({ image: "", remove_bg: "" })} />
      <div>
        <Toggle label={busy ? "Removing background…" : "Remove background"} checked={cut} onChange={toggleCut} />
        <p className="mt-1 text-[12px] text-ink-400">{cut ? "The main object is placed straight on the video background." : "Not needed for PNGs that are already transparent."}</p>
      </div>
      {images.length > 0 && (
        <Field label="From your library">
          <div className="grid grid-cols-6 gap-2">
            {images.map((a) => (
              <button key={a.id} title={a.displayName} onClick={() => setRow({ image: abs(a) })} className={`aspect-square overflow-hidden rounded-lg bg-ink-800 ring-1 transition-shadow hover:ring-line-strong ${row.image === abs(a) ? "ring-2 ring-brand-500" : "ring-line"}`}>
                {a.thumbnail && <img src={fileUrl(a.thumbnail)} className="h-full w-full object-cover" alt="" />}
              </button>
            ))}
          </div>
        </Field>
      )}
      <Field label="Zoom"><Slider value={zoom} min={1} max={4} step={0.05} format={(v) => `${v.toFixed(2)}×`} onChange={(v) => frame(v, px, py)} /></Field>
      <div className="grid grid-cols-2 gap-4">
        <Field label="Focus ←→"><Slider value={px} min={0} max={1} step={0.01} format={(v) => `${Math.round(v * 100)}%`} onChange={(v) => frame(zoom, v, py)} /></Field>
        <Field label="Focus ↑↓"><Slider value={py} min={0} max={1} step={0.01} format={(v) => `${Math.round(v * 100)}%`} onChange={(v) => frame(zoom, px, v)} /></Field>
      </div>
      <Field label="Fit" hint={fit === "fill" ? "The picture covers the whole box; the edges may be cropped." : fit === "fit" ? "The whole picture is shown, with empty space if its shape differs." : "The picture is stretched to the box; its shape changes."}>
        <Segmented value={fit} options={[{ value: "fill", label: "Fill" }, { value: "fit", label: "Fit" }, { value: "stretch", label: "Stretch" }]} onChange={(v) => setRow({ fit: v })} />
      </Field>
      <Field label="Size"><Slider value={photo.transform.scale} min={0.3} max={1.6} step={0.01} format={(v) => `${Math.round(v * 100)}%`} onChange={(v) => edit((d) => D.setPhotoScale(d, v))} /></Field>
      <Advanced>
        <div className="grid grid-cols-2 gap-4">
          <Field label="Move ←→"><Slider value={0} min={-200} max={200} onChange={(v) => edit((d) => D.movePhoto(d, v, 0))} format={() => "nudge"} /></Field>
          <Field label="Move ↑↓"><Slider value={0} min={-200} max={200} onChange={(v) => edit((d) => D.movePhoto(d, 0, v))} format={() => "nudge"} /></Field>
        </div>
        <Field label="Corner radius"><Slider value={img.cornerRadius} min={0} max={200} unit="px" onChange={(v) => edit((d) => D.eachImage(d, (i) => (i.cornerRadius = v)))} /></Field>
        <Toggle label="Drop shadow" checked={!!img.shadow} onChange={(on) => edit((d) => D.eachImage(d, (i) => (i.shadow = on ? { color: "#00000055", offset: { x: 0, y: 14 }, blur: 36 } : undefined)))} />
      </Advanced>
    </div>
  );
}

// ─── 3 Background ────────────────────────────────────────────────────────────

function BackgroundSection() {
  const { template: t, edit } = useStudio();
  const mode = D.backgroundMode(t!);
  const { a, b, angle } = D.backgroundColors(t!);
  const bgImage = t!.item[0]?.background.image;
  const setMode = (m: D.BackgroundMode) => {
    if (m === "solid") edit((d) => D.setBackgroundFill(d, { type: "solid", color: a }));
    if (m === "gradient") edit((d) => D.setBackgroundFill(d, D.gradient(a, b === a ? "#6552f5" : b, angle)));
    if (m === "image" && !bgImage) void chooseImage();
    else if (m !== "image") edit((d) => D.setBackgroundImage(d, null));
  };
  const chooseImage = async () => {
    const f = await pickFile("Images", IMAGE_EXT);
    if (f) edit((d) => D.setBackgroundImage(d, absRef(f)));
  };
  const setImg = (patch: { opacity?: number; blur?: number }) => edit((d) => D.scenesOf(d).forEach((s) => s.background.image && Object.assign(s.background.image, patch)));
  return (
    <Section icon={<PaintBucket size={16} />} title="Background" summary={mode === "solid" ? "Solid color" : mode === "gradient" ? "Gradient" : "Image"}>
      <Segmented value={mode} options={[{ value: "solid", label: "Solid" }, { value: "gradient", label: "Gradient" }, { value: "image", label: "Image" }]} onChange={setMode} />
      {mode === "solid" && <Field label="Color"><ColorField value={a} onChange={(c) => edit((d) => D.setBackgroundFill(d, { type: "solid", color: c }))} /></Field>}
      {mode === "gradient" && (
        <>
          <div className="flex gap-4">
            <Field label="From"><ColorField value={a} onChange={(c) => edit((d) => D.setBackgroundFill(d, D.gradient(c, b, angle)))} /></Field>
          </div>
          <Field label="To"><ColorField value={b} onChange={(c) => edit((d) => D.setBackgroundFill(d, D.gradient(a, c, angle)))} /></Field>
          <Field label="Angle"><Slider value={angle} min={0} max={360} unit="°" onChange={(v) => edit((d) => D.setBackgroundFill(d, D.gradient(a, b, v)))} /></Field>
        </>
      )}
      {mode === "image" && bgImage && (
        <>
          <FileButton label="Replace…" name={baseName(bgImage.source.path)} onPick={chooseImage} onClear={() => setMode("solid")} />
          <Field label="Opacity"><Slider value={bgImage.opacity} min={0.1} max={1} step={0.05} format={(v) => `${Math.round(v * 100)}%`} onChange={(v) => setImg({ opacity: v })} /></Field>
          <Field label="Blur"><Slider value={bgImage.blur} min={0} max={40} unit="px" onChange={(v) => setImg({ blur: v })} /></Field>
          <Field label="Behind the image"><ColorField value={a} onChange={(c) => edit((d) => D.setBackgroundFill(d, { type: "solid", color: c }))} /></Field>
        </>
      )}
    </Section>
  );
}

// ─── 4 Timer ─────────────────────────────────────────────────────────────────

const PRESETS: { value: TimerPreset; label: string }[] = [
  { value: "progressRing", label: "Progress Ring" },
  { value: "minimalCircle", label: "Minimal Circle" },
  { value: "bigNumber", label: "Big Number" },
  { value: "progressBar", label: "Progress Bar" },
  { value: "radial", label: "Radial" },
  { value: "digital", label: "Digital" },
  { value: "segmented", label: "Segmented" },
];

function TimerSection() {
  const { template: t, edit } = useStudio();
  const el = D.first(t!, "Timer");
  if (!el || el.content.type !== "timer") return null;
  const timer = el.content;
  const set = (fn: (x: typeof timer) => void) => edit((d) => D.eachTimer(d, fn));
  return (
    <Section icon={<TimerIcon size={16} />} title="Timer" summary={`${PRESETS.find((p) => p.value === timer.preset)?.label} · ${timer.countdownMs / 1000}s · answer ${D.answerSeconds(t!)}s`}>
      <Toggle label="Show timer" checked={el.visible} onChange={(v) => edit((d) => D.setVisible(d, ["Timer"], v))} />
      <Field label="Style"><Select value={timer.preset} options={PRESETS} onChange={(v) => set((x) => (x.preset = v))} /></Field>
      <Field label="Duration"><Slider value={timer.countdownMs / 1000} min={1} max={15} step={1} unit="s" onChange={(v) => edit((d) => D.setCountdown(d, v))} /></Field>
      <Field label="Answer time" hint="How long the answer stays on screen."><Slider value={D.answerSeconds(t!)} min={0.5} max={5} step={0.1} unit="s" onChange={(v) => edit((d) => D.setAnswerSeconds(d, v))} /></Field>
      <Field label="Color"><ColorField value={timer.style.primary} onChange={(v) => set((x) => (x.style.primary = v))} /></Field>
      <Field label="Size"><Slider value={el.transform.scale} min={0.5} max={1.8} step={0.05} format={(v) => `${Math.round(v * 100)}%`} onChange={(v) => edit((d) => D.elementsNamed(d, "Timer").forEach((e) => (e.transform.scale = v)))} /></Field>
      <Advanced>
        <Field label="Track color"><ColorField value={timer.style.track} onChange={(v) => set((x) => (x.style.track = v))} /></Field>
        <Field label="Number color"><ColorField value={timer.style.textColor} onChange={(v) => set((x) => (x.style.textColor = v))} /></Field>
        <Field label="Thickness"><Slider value={timer.style.thickness} min={4} max={40} unit="px" onChange={(v) => set((x) => (x.style.thickness = v))} /></Field>
        <Toggle label="Show number" checked={timer.style.showNumber} onChange={(v) => set((x) => (x.style.showNumber = v))} />
      </Advanced>
    </Section>
  );
}

// ─── 5 Answer ────────────────────────────────────────────────────────────────

/** Small preview of an entry's photo (the file may live outside the library, so allow it first). */
function Thumb({ path, cut }: { path?: string; cut?: boolean }) {
  const [src, setSrc] = useState<string>();
  useEffect(() => {
    let live = true;
    setSrc(undefined);
    if (!path) return;
    // With the background removed the video shows the cut-out, so the thumbnail does too.
    const shown = cut ? api.removeBackground(path).catch(() => path) : Promise.resolve(path);
    shown
      .then(async (p) => {
        await api.allowFile(p);
        if (live) setSrc(fileUrl(p));
      })
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [path, cut]);
  return (
    <span className="grid h-5 w-5 shrink-0 place-items-center overflow-hidden rounded bg-ink-700 text-ink-400">
      {src ? <img src={src} alt="" className="h-full w-full object-cover" /> : <ImageIcon size={12} />}
    </span>
  );
}

function AnswerSection() {
  const { rows, active, row, setRow, selectRow, addRow, removeRow } = useStudio();
  const field = (key: keyof Row, label: string, placeholder: string) => (
    <Field label={label}><Text value={row[key] ?? ""} placeholder={placeholder} onChange={(v) => setRow({ [key]: v })} /></Field>
  );
  return (
    <Section icon={<Clapperboard size={16} />} title="Answers" summary={`${rows.length} question${rows.length > 1 ? "s" : ""} · ${rows.map((r) => r.word).filter(Boolean).join(", ") || "empty"}`} defaultOpen>
      <p className="text-[12px] text-ink-400">Each entry is one question followed by its answer, in this order.</p>
      <div className="flex flex-wrap gap-2">
        {rows.map((r, i) => (
          <div key={i} className={`flex h-8 items-center rounded-lg ring-1 transition-colors ${i === active ? "bg-ink-800 ring-brand-500" : "bg-ink-850 ring-line hover:bg-ink-800"}`}>
            <button className="flex h-full max-w-[160px] items-center gap-2 pl-2 pr-3 text-[13px]" onClick={() => selectRow(i)}>
              <Thumb path={r.image} cut={r.remove_bg === "1"} />
              <span className="font-mono text-[12px] text-ink-400">{i + 1}</span>
              <span className="truncate">{r.word || "New word"}</span>
            </button>
            {rows.length > 1 && (
              <button className="grid h-full w-8 place-items-center text-ink-400 transition-colors hover:text-fg" title="Remove this question" aria-label="Remove this question" onClick={() => removeRow(i)}>
                <Trash2 size={16} />
              </button>
            )}
          </div>
        ))}
        <button className="btn !h-8" onClick={addRow}><Plus size={16} />Add Question</button>
      </div>
      {field("word", `Word for question ${active + 1}`, "e.g. Pencil")}
      {field("pronunciation", "Pronunciation (IPA)", "/ˈpensəl/")}
      <ImageFields />
    </Section>
  );
}

// ─── Language flag ───────────────────────────────────────────────────────────

function FlagSection() {
  const { template: t, edit, info } = useStudio();
  const flag = D.first(t!, "Flag");
  if (!flag || flag.content.type !== "image") return null;
  const current = D.currentFlag(t!);
  const lang = D.LANGUAGES.find((l) => l.code === current);
  const setFlag = (code: string) => edit((d) => D.setFlag(d, code));
  return (
    <Section icon={<Languages size={16} />} title="Language & Counter" summary={`${lang?.name ?? "English"} flag · ${D.isVisible(t!, "Progress") ? "counter on" : "counter off"}`}>
      <Toggle label="Show language flag" checked={D.isVisible(t!, "Flag")} onChange={(v) => edit((d) => D.setVisible(d, ["Flag"], v))} />
      <div className="grid grid-cols-5 gap-2">
        {D.LANGUAGES.map((l) => (
          <button key={l.code} title={l.name} onClick={() => setFlag(l.code)} aria-pressed={current === l.code} className={`flex flex-col items-center gap-1 rounded-lg p-2 text-[12px] ring-1 transition-colors ${current === l.code ? "bg-ink-800 ring-1 ring-brand-500" : "bg-ink-850 ring-line hover:bg-ink-800"}`}>
            <img src={fileUrl(`${info?.paths.builtinAssets}/flags/${l.code}.png`)} alt="" className="h-9 w-9 rounded-full object-cover" />
            {l.name}
          </button>
        ))}
      </div>
      <Toggle label="Show question counter (1/3)" checked={D.isVisible(t!, "Progress")} onChange={(v) => edit((d) => D.setVisible(d, ["Progress"], v))} />
      <p className="text-[12px] text-ink-400">The counter follows the questions in Answers and hides when there is only one.</p>
    </Section>
  );
}

// ─── Closing ─────────────────────────────────────────────────────────────────

function ClosingSection() {
  const { template: t, edit } = useStudio();
  const head = D.textOf(D.first(t!, "Headline"));
  const sub = D.textOf(D.first(t!, "Call to action", "Subline"));
  if (!head && !sub) return null;
  const setText = (names: string[], v: string) => edit((d) => D.eachText(d, names, (e) => (e.content = v)));
  return (
    <Section icon={<Flag size={16} />} title="Closing Screen" summary={head?.content ?? sub?.content}>
      {head && <Field label="Headline"><Text value={head.content} multiline onChange={(v) => setText(["Headline"], v)} /></Field>}
      {sub && <Field label="Call to action"><Text value={sub.content} multiline onChange={(v) => setText(["Call to action", "Subline"], v)} /></Field>}
    </Section>
  );
}

// ─── 6 Typography ────────────────────────────────────────────────────────────

function TypographySection() {
  const { template: t, edit, fonts } = useStudio();
  const h = t!.theme.headingFont;
  const b = t!.theme.bodyFont;
  const head = D.first(t!, ...D.HEADING_ROLES);
  const body = D.first(t!, ...D.BODY_ROLES);
  const hc = D.textOf(head)?.style.color ?? t!.theme.text;
  const bc = D.textOf(body)?.style.color ?? t!.theme.text;
  const opts = fonts.map((f) => ({ value: f, label: f }));
  return (
    <Section icon={<CaseSensitive size={16} />} title="Typography" summary={`${h.family} + ${b.family}`}>
      <Field label="Text color">
        <Segmented value={D.textTone(t!)} options={[{ value: "light", label: "White Text" }, { value: "dark", label: "Dark Text" }]} onChange={(v) => v !== "custom" && edit((d) => D.setTextTone(d, v))} />
      </Field>
      <Field label="Heading font"><Select value={h.family} options={opts} onChange={(v) => edit((d) => D.setHeadingFont(d, v, h.weight))} /></Field>
      <div className="grid grid-cols-2 gap-3">
        <Field label="Heading weight"><Select value={h.weight} options={WEIGHTS} onChange={(v) => edit((d) => D.setHeadingFont(d, h.family, v))} /></Field>
        <Field label="Heading color"><ColorField value={hc} onChange={(v) => edit((d) => D.setRoleColor(d, D.HEADING_ROLES, v))} /></Field>
      </div>
      <Field label="Body font"><Select value={b.family} options={opts} onChange={(v) => edit((d) => D.setBodyFont(d, v, b.weight))} /></Field>
      <div className="grid grid-cols-2 gap-3">
        <Field label="Body weight"><Select value={b.weight} options={WEIGHTS} onChange={(v) => edit((d) => D.setBodyFont(d, b.family, v))} /></Field>
        <Field label="Body color"><ColorField value={bc} onChange={(v) => edit((d) => D.setRoleColor(d, D.BODY_ROLES, v))} /></Field>
      </div>
      <Advanced>
        <Toggle label="Italic body text" checked={!!D.textOf(body)?.style.font.italic} onChange={(v) => edit((d) => D.eachText(d, D.BODY_ROLES, (x) => (x.style.font.italic = v)))} />
        <Toggle label="Uppercase vocabulary word" checked={D.textOf(D.first(t!, "Word"))?.style.case === "upper"} onChange={(v) => edit((d) => D.eachText(d, ["Word"], (x) => (x.style.case = v ? "upper" : "none")))} />
      </Advanced>
    </Section>
  );
}

// ─── 7 Audio ─────────────────────────────────────────────────────────────────

const titleCase = (s: string) => s.replace(/-/g, " ").replace(/^./, (c) => c.toUpperCase());

/**
 * Picks a sound and lets you hear it: choosing an entry plays it right away
 * (so arrowing through the list auditions each one) and the button replays or
 * stops it. No need to start the video preview.
 */
function SoundPicker({ label, kind, categories, value, onChange }: { label: string; kind: "sound" | "music"; categories?: string[]; value?: AssetRef; onChange: (r: AssetRef | null) => void }) {
  const { assets, info } = useStudio();
  const [playing, setPlaying] = useState(false);
  const all = assets.filter((a) => a.kind === kind && a.status.type === "ok");
  const shown = categories ? all.filter((a) => categories.includes(a.category)) : all;
  const groups = (categories ?? [...new Set(all.map((a) => a.category))]).map((c) => ({ c, items: shown.filter((a) => a.category === c) })).filter((g) => g.items.length);
  const current = value ? all.find((a) => a.path === value.path && a.scope === value.scope) : undefined;
  const inList = current && shown.includes(current);
  const urlOf = (r: AssetRef) => fileUrl(r.scope === "absolute" ? r.path : `${r.scope === "builtin" ? info?.paths.builtinAssets : info?.libraryDir}/${r.path}`);
  const play = async (r?: AssetRef) => {
    if (!r) return;
    if (r.scope === "absolute") await api.allowFile(r.path).catch(() => undefined);
    playSound(urlOf(r), { maxMs: kind === "music" ? 10_000 : 0, onStop: () => setPlaying(false) });
    setPlaying(true);
  };
  useEffect(() => stopSound, []);
  return (
    <Field label={label}>
      <div className="flex gap-2">
        <select
          className="field min-w-0 flex-1 appearance-none"
          value={value ? (inList ? `${value.scope}:${value.path}` : "custom") : "none"}
          onChange={async (e) => {
            const v = e.target.value;
            if (v === "none") return stopSound(), onChange(null);
            if (v === "custom") return;
            if (v === "browse") {
              const f = await pickFile("Audio", AUDIO_EXT);
              if (!f) return;
              onChange(absRef(f));
              return void play(absRef(f));
            }
            const a = shown.find((x) => `${x.scope}:${x.path}` === v);
            if (a) {
              onChange(refOf(a));
              void play(refOf(a));
            }
          }}
        >
          <option value="none">None</option>
          {value && !inList && <option value="custom">{current?.displayName ?? baseName(value.path)}</option>}
          {groups.map((g) => (
            <optgroup key={g.c} label={titleCase(g.c || "Other")}>
              {g.items.map((a) => (
                <option key={a.id} value={`${a.scope}:${a.path}`}>{a.displayName}</option>
              ))}
            </optgroup>
          ))}
          <option value="browse">Choose a File…</option>
        </select>
        <button className="btn !w-7 shrink-0 !p-0" disabled={!value} title={playing ? "Stop" : "Listen"} aria-label={playing ? "Stop" : "Listen"} onClick={() => (playing ? stopSound() : void play(value))}>
          {playing ? <Square size={16} /> : <Play size={16} className="translate-x-px" />}
        </button>
      </div>
    </Field>
  );
}

function AudioSection() {
  const { template: t, edit } = useStudio();
  const music = t!.music[0];
  const reveal = D.revealClip(t!);
  const timer = D.first(t!, "Timer");
  const sounds = timer?.content.type === "timer" ? timer.content.sounds : undefined;
  const hasWord = D.hasRole(t!, "Word");
  const closing = D.closingClip(t!);
  const summary = [music && "Music", sounds?.tick && "Tick", reveal && "Reveal", closing && "Closing"].filter(Boolean).join(" · ") || "Silent";
  return (
    <Section icon={<Music2 size={16} />} title="Audio" summary={summary}>
      <SoundPicker label="Background music" kind="music" value={music?.source} onChange={(r) => edit((d) => D.setMusic(d, r, d.music[0]?.volume ?? 0.35))} />
      {music && <Field label="Music volume"><Slider value={music.volume} min={0} max={1} step={0.05} format={(v) => `${Math.round(v * 100)}%`} onChange={(v) => edit((d) => d.music[0] && (d.music[0].volume = v))} /></Field>}
      {timer && (
        <>
          <SoundPicker label="Countdown tick" kind="sound" categories={["timer", "countdown"]} value={sounds?.tick} onChange={(r) => edit((d) => D.eachTimer(d, (x) => (x.sounds.tick = r ?? undefined)))} />
          <SoundPicker label="Time's up" kind="sound" categories={["countdown", "general", "risers"]} value={sounds?.finish} onChange={(r) => edit((d) => D.eachTimer(d, (x) => (x.sounds.finish = r ?? undefined)))} />
        </>
      )}
      {t!.outro.length > 0 && <SoundPicker label="Closing Screen Sound" kind="sound" value={closing?.source} onChange={(r) => edit((d) => D.setClosingSound(d, r, closing?.volume ?? 0.5))} />}
      {hasWord && <SoundPicker label="Answer reveal" kind="sound" categories={["answer-reveal", "general", "camera"]} value={reveal?.source} onChange={(r) => edit((d) => D.setRevealSound(d, r, reveal?.volume ?? 0.8))} />}
    </Section>
  );
}

// ─── 8 Animation ─────────────────────────────────────────────────────────────

function AnimationSection() {
  const { template: t, edit } = useStudio();
  const cur = D.detectEntrance(t!);
  const apply = (p: Partial<typeof cur>) => edit((d) => D.setEntrance(d, p.style ?? cur.style, p.durationMs ?? cur.durationMs, p.staggerMs ?? cur.staggerMs));
  const transition = t!.item[1]?.transitionIn.kind.type ?? "cut";
  const setTransition = (kind: string) =>
    edit((d) => {
      for (const s of D.scenesOf(d)) if (s !== d.item[0]) s.transitionIn = { ...s.transitionIn, kind: { type: kind } as typeof s.transitionIn.kind, durationMs: kind === "cut" ? 0 : 400 };
    });
  return (
    <Section icon={<Wand2 size={16} />} title="Animation" summary={`${cur.style === "none" ? "No" : cur.style[0]!.toUpperCase() + cur.style.slice(1)} entrance`}>
      <Field label="Entrance">
        <Segmented value={cur.style} options={[{ value: "none", label: "None" }, { value: "fade", label: "Fade" }, { value: "zoom", label: "Zoom" }, { value: "pop", label: "Pop" }, { value: "slide", label: "Slide" }]} onChange={(v) => apply({ style: v })} />
      </Field>
      <Field label="Speed"><Slider value={cur.durationMs} min={200} max={1200} step={50} unit="ms" onChange={(v) => apply({ durationMs: v })} /></Field>
      <Advanced>
        <Field label="Delay between items"><Slider value={cur.staggerMs} min={0} max={500} step={50} unit="ms" onChange={(v) => apply({ staggerMs: v })} /></Field>
        <Field label="Scene transition">
          <Select value={transition} options={[{ value: "cut", label: "Cut" }, { value: "crossfade", label: "Crossfade" }, { value: "zoom", label: "Zoom" }]} onChange={setTransition} />
        </Field>
      </Advanced>
    </Section>
  );
}

// ─── 9 Layout ────────────────────────────────────────────────────────────────

function LayoutSection() {
  const { template: t, edit } = useStudio();
  const align = D.textOf(D.first(t!, "Word", "Title"))?.style.align ?? "center";
  const row = (label: string, names: string[]) =>
    D.hasRole(t!, ...names) && <Toggle key={label} label={label} checked={D.isVisible(t!, ...names)} onChange={(v) => edit((d) => D.setVisible(d, names, v))} />;
  return (
    <Section icon={<LayoutGrid size={16} />} title="Layout" summary="Spacing, alignment, visibility">
      <Field label="Text alignment">
        <Segmented value={align} options={[{ value: "left", label: <AlignLeft size={16} className="mx-auto" /> }, { value: "center", label: "Center" }, { value: "right", label: "Right" }]} onChange={(v) => edit((d) => D.eachText(d, D.TEXT_ROLES, (x) => (x.style.align = v)))} />
      </Field>
      <Field label="Spacing under the word"><Slider value={D.answerGap(t!)} min={0} max={140} unit="px" onChange={(v) => edit((d) => D.setAnswerGap(d, v))} /></Field>
      <div className="space-y-3 rounded-xl bg-ink-850 p-4 ring-1 ring-line">
        <p className="flex items-center gap-2 text-[12px] text-ink-300"><Film size={16} className="text-ink-400" /> Show and hide</p>
        {row("Title", ["Title"])}
        {row("Image", ["Photo", "Photo card"])}
        {row("Timer", ["Timer"])}
        {row("Pronunciation", ["Pronunciation"])}
        {row("Decorations", D.DECORATION_NAMES)}
      </div>
    </Section>
  );
}
