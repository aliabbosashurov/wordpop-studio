import { Pause, Play, RotateCcw, Volume2, VolumeX } from "lucide-react";
import { useEffect, useLayoutEffect, useRef, useState } from "react";
import * as D from "../lib/design";
import { totalDurationMs } from "../lib/design";
import { FORMAT_LIST } from "../lib/format";
import { previewAudioUrl, preparePreview, renderFrame, type PreviewFrame } from "../lib/ipc";
import { useStudio } from "../store";
import { Segmented } from "./controls";
import { FormatChooser } from "./FormatChooser";

function paint(canvas: HTMLCanvasElement, f: PreviewFrame) {
  if (canvas.width !== f.width || canvas.height !== f.height) {
    canvas.width = f.width;
    canvas.height = f.height;
  }
  canvas.getContext("2d")?.putImageData(new ImageData(f.pixels, f.width, f.height), 0, 0);
}

/**
 * While playing, frames are drawn at no more than this many pixels on the long side and the browser
 * enlarges them: a full-size frame can take longer to draw than the 33 ms a frame has. Paused frames
 * are always full quality.
 */
const PLAY_LONG_SIDE = 1200;

/** Largest box with the canvas aspect ratio that fits the stage. */
function fit(stage: { w: number; h: number }, cw: number, ch: number) {
  const k = Math.min(stage.w / cw, stage.h / ch);
  return k > 0 ? { w: Math.floor(cw * k), h: Math.floor(ch * k) } : { w: 0, h: 0 };
}

/** The preview: first the choice of video shape, then the live stage. */
export function Preview() {
  const chosen = useStudio((s) => s.format !== null);
  return chosen ? <Stage /> : <FormatChooser />;
}

/**
 * Live preview. Frames come from the same Rust renderer that exports the
 * video, rendered at the exact device-pixel size of the stage (so nothing is
 * resampled by the browser), and the sound is the export's own mix.
 */
function Stage() {
  const { template, rows, active, playing, format, setTime, setPlaying, seek, setFormat } = useStudio();
  const time = useStudio((s) => s.time);
  const canvas = useRef<HTMLCanvasElement>(null);
  const stageRef = useRef<HTMLDivElement>(null);
  const audio = useRef<HTMLAudioElement | null>(null);
  const [stage, setStage] = useState({ w: 0, h: 0 });
  const [muted, setMuted] = useState(false);
  const [hasSound, setHasSound] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const cw = template?.canvas.width ?? 1080;
  const ch = template?.canvas.height ?? 1920;
  const box = fit(stage, cw, ch);
  const dpr = typeof window === "undefined" ? 1 : window.devicePixelRatio || 1;
  const scale = box.w > 0 ? Math.min(1, (box.w * dpr) / cw) : 0.4;

  const latest = useRef({ template, rows, time, scale, playing });
  latest.current = { template, rows, time, scale, playing };
  const prepared = useRef<{ template: unknown; rows: unknown }>({ template: null, rows: null });
  const busy = useRef(false);
  /** What the canvas shows now, so an unchanged picture is not drawn again. */
  const shown = useRef<{ key: string; template: unknown; rows: unknown }>({ key: "", template: null, rows: null });
  const dirty = useRef(true);
  const total = template ? totalDurationMs(template, rows.length) : 1;

  useLayoutEffect(() => {
    const el = stageRef.current;
    if (!el) return;
    const ro = new ResizeObserver(([e]) => setStage({ w: e.contentRect.width, h: e.contentRect.height }));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const pump = useRef(async () => {
    if (busy.current) return;
    busy.current = true;
    try {
      while (dirty.current) {
        dirty.current = false;
        const { template: t, rows: r, time: ms, scale: sc, playing: pl } = latest.current;
        if (!t || !canvas.current) break;
        // The video is rebuilt once per edit; frames then only need the time.
        if (prepared.current.template !== t || prepared.current.rows !== r) {
          await preparePreview(t, r);
          prepared.current = { template: t, rows: r };
        }
        // Playback draws smaller and cheaper; every paused frame is export quality.
        const drawScale = pl ? Math.min(sc, PLAY_LONG_SIDE / Math.max(t.canvas.width, t.canvas.height)) : sc;
        const fps = t.canvas.fps.num / t.canvas.fps.den;
        const key = `${Math.floor((ms * fps) / 1000)}|${drawScale.toFixed(3)}|${pl}`;
        if (shown.current.key === key && shown.current.template === t && shown.current.rows === r) continue;
        const frame = await renderFrame(ms, drawScale, pl);
        shown.current = { key, template: t, rows: r };
        paint(canvas.current, frame);
        setError(null);
      }
    } catch (e) {
      setError(String(e));
    } finally {
      busy.current = false;
    }
  });

  useEffect(() => {
    dirty.current = true;
    void pump.current();
  }, [template, rows, time, scale, playing]);

  // Soundtrack: mixed by the export mixer, rebuilt (debounced) when the design changes.
  useEffect(() => {
    if (!template) return;
    let cancelled = false;
    const id = window.setTimeout(async () => {
      try {
        const url = await previewAudioUrl(template, rows);
        if (cancelled) return;
        setHasSound(!!url);
        if (!url) {
          audio.current?.pause();
          audio.current = null;
          return;
        }
        const a = new Audio(url);
        a.preload = "auto";
        a.currentTime = latest.current.time / 1000;
        audio.current?.pause();
        audio.current = a;
        if (latest.current.playing) void a.play().catch(() => {});
      } catch (e) {
        if (!cancelled) setError(String(e));
      }
    }, 350);
    return () => {
      cancelled = true;
      window.clearTimeout(id);
    };
  }, [template, rows]);

  useEffect(() => {
    if (audio.current) audio.current.muted = muted;
  }, [muted, hasSound, template]);

  // Play / pause / seek the soundtrack in step with the timeline.
  useEffect(() => {
    const a = audio.current;
    if (!a) return;
    if (!playing) {
      a.pause();
      return;
    }
    a.currentTime = latest.current.time / 1000;
    void a.play().catch(() => {});
    return () => a.pause();
  }, [playing, hasSound, template]);

  useEffect(() => {
    const a = audio.current;
    if (a && !playing && Math.abs(a.currentTime * 1000 - time) > 40) a.currentTime = time / 1000;
  }, [time, playing]);

  // Playback clock, locked to the audio when there is one so sound and picture can't drift.
  useEffect(() => {
    if (!playing) return;
    let raf = 0;
    let last = performance.now();
    let lastFrame = -1;
    const tick = (now: number) => {
      const a = audio.current;
      const next = a && !a.paused && a.readyState > 2 ? a.currentTime * 1000 : latest.current.time + (now - last);
      last = now;
      if (next >= total) {
        setTime(0);
        setPlaying(false);
        return;
      }
      // The picture only changes 30 times a second; do not wake the interface more often than that.
      const t = latest.current.template;
      const frame = Math.floor((next * (t ? t.canvas.fps.num / t.canvas.fps.den : 30)) / 1000);
      if (frame !== lastFrame) {
        lastFrame = frame;
        setTime(next);
      }
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [playing, total, setTime, setPlaying]);

  /** Timecode as m:ss.t, like a camera readout. */
  const fmt = (ms: number) => {
    const t = Math.floor(ms / 100);
    return `${Math.floor(t / 600)}:${String(Math.floor((t % 600) / 10)).padStart(2, "0")}.${t % 10}`;
  };

  return (
    <div className="relative flex h-full min-w-0 flex-col items-center gap-4 px-6 pb-6 pt-14">
      <div className="flex flex-wrap items-center justify-center gap-3">
        <Segmented
          label="Scene"
          value="x"
          options={[
            { value: "q", label: "Question" },
            { value: "a", label: "Answer" },
            { value: "all", label: "Full Video" },
          ]}
          onChange={(v) => (v === "all" ? (setTime(0), setPlaying(true)) : seek(v === "q" ? "question" : "answer", false, active))}
        />
        <Segmented
          label="Video shape"
          value={format ?? "vertical"}
          options={FORMAT_LIST.map((f) => ({ value: f.id, label: f.ratio, name: `${f.name} (${f.ratio})` }))}
          onChange={(f) => void setFormat(f)}
        />
      </div>
      <div ref={stageRef} className="relative min-h-0 w-full flex-1">
        {/* Whole-pixel position and the design's own background behind the frame: a half-pixel offset
            over black would draw a dark hairline along the top edge. */}
        <div
          className="absolute overflow-hidden rounded-2xl"
          style={{ left: Math.floor((stage.w - box.w) / 2), top: Math.floor((stage.h - box.h) / 2), width: box.w, height: box.h, background: template ? D.backgroundColors(template).a : "#000", boxShadow: "var(--frame-shadow)" }}
        >
          {/* Exact pixel box: the canvas is never stretched, so geometry matches the export. */}
          <canvas ref={canvas} style={{ width: box.w, height: box.h, display: "block" }} />
          {error && <div className="absolute inset-x-3 bottom-3 rounded-lg bg-red-950/90 p-3 text-[12px] text-red-200">{error}</div>}
        </div>
      </div>
      <div className="flex w-full max-w-[720px] items-center gap-4 rounded-xl bg-ink-850 px-4 py-3 ring-1 ring-line">
        <button className="btn !h-14 !w-14 shrink-0 !rounded-full !p-0 btn-primary" onClick={() => (playing ? setPlaying(false) : (time >= total - 50 && setTime(0), setPlaying(true)))} aria-label={playing ? "Pause" : "Play"}>
          {playing ? <Pause size={24} /> : <Play size={24} className="translate-x-0.5" />}
        </button>
        <input type="range" aria-label="Playback position" aria-valuetext={`${fmt(time)} of ${fmt(total)}`} className="min-w-0 flex-1" min={0} max={total} step={33} value={Math.min(time, total)} onChange={(e) => (setPlaying(false), setTime(Number(e.target.value)))} />
        <span className="shrink-0 whitespace-nowrap text-right font-mono text-[12px] tabular-nums text-ink-300">
          {fmt(time)} / {fmt(total)}
        </span>
        <button
          className={`btn !h-11 !w-11 shrink-0 !rounded-full !p-0 ${muted || !hasSound ? "" : "text-brand-500"}`}
          onClick={() => setMuted((m) => !m)}
          aria-pressed={muted}
          aria-label={muted ? "Unmute" : "Mute"}
          title={hasSound ? (muted ? "Unmute" : "Mute") : "This design has no sound — add music in Audio"}
        >
          {muted || !hasSound ? <VolumeX size={20} /> : <Volume2 size={20} />}
        </button>
        <button className="btn !h-11 !w-11 shrink-0 !rounded-full !p-0" onClick={() => (setPlaying(false), setTime(0))} title="Back to Start" aria-label="Back to start">
          <RotateCcw size={20} />
        </button>
      </div>
    </div>
  );
}
