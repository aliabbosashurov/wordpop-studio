import { useEffect, useMemo, useRef, useState } from "react";
import { renderThumbnail, type PreviewFrame, type ThumbnailArgs } from "../lib/ipc";
import { hasThumbnail, slotPicks, validHighlight } from "../lib/thumbnail";
import { useStudio } from "../store";
import type { Template } from "../types/generated/Template";

/**
 * The thumbnail as pixels, drawn by the renderer that saves it. Redraws (briefly delayed) when anything it shows
 * changes; the previous picture stays until the next one is ready.
 */
export function useThumbnailFrame(args: ThumbnailArgs, scale: number, placeholders: boolean): { frame: PreviewFrame | null; error: string | null } {
  const [state, setState] = useState<{ frame: PreviewFrame | null; error: string | null }>({ frame: null, error: null });
  useEffect(() => {
    let live = true;
    const timer = setTimeout(() => {
      renderThumbnail(args, scale, placeholders)
        .then((frame) => live && setState({ frame, error: null }))
        .catch((e) => live && setState((s) => ({ ...s, error: String(e) })));
    }, 120);
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [args, scale, placeholders]);
  return state;
}

/**
 * Paints a frame. With `cssWidth` it is drawn smaller, at the device's own pixel size and smoothly, which is how a
 * feed shows it; without, it keeps its pixels and CSS decides the size.
 */
export function FrameCanvas({ frame, className, cssWidth }: { frame: PreviewFrame | null; className?: string; cssWidth?: number }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = ref.current;
    if (!c || !frame) return;
    const source = document.createElement("canvas");
    source.width = frame.width;
    source.height = frame.height;
    source.getContext("2d")?.putImageData(new ImageData(frame.pixels, frame.width, frame.height), 0, 0);
    if (cssWidth === undefined) {
      c.width = frame.width;
      c.height = frame.height;
      c.getContext("2d")?.drawImage(source, 0, 0);
      return;
    }
    const dpr = window.devicePixelRatio || 1;
    c.width = Math.round(cssWidth * dpr);
    c.height = Math.round((cssWidth * frame.height * dpr) / frame.width);
    const ctx = c.getContext("2d");
    if (!ctx) return;
    ctx.imageSmoothingQuality = "high";
    ctx.drawImage(source, 0, 0, c.width, c.height);
  }, [frame, cssWidth]);
  return <canvas ref={ref} className={className} style={cssWidth === undefined ? undefined : { width: cssWidth, aspectRatio: frame ? `${frame.width} / ${frame.height}` : undefined }} />;
}

/** A thumbnail drawn by the same renderer that saves it. */
export function ThumbnailCanvas({ args, scale, placeholders, className }: { args: ThumbnailArgs; scale: number; placeholders: boolean; className?: string }) {
  const { frame, error } = useThumbnailFrame(args, scale, placeholders);
  return (
    <>
      <FrameCanvas frame={frame} className={className} />
      {error && <span className="sr-only" role="alert">{error}</span>}
    </>
  );
}

/** The arguments for drawing `template`'s thumbnail from the current video and what the user typed. */
export function useThumbnailArgs(template: Template | null): ThumbnailArgs | null {
  const { rows, format, thumb } = useStudio();
  return useMemo(() => {
    if (!template || !hasThumbnail(template)) return null;
    const design = template.thumbnail;
    const title = thumb.title ?? design.title.default;
    return { template, rows, picks: slotPicks(rows, thumb.picks, design.frames), title, highlight: validHighlight(title, thumb.highlight), vertical: format === "vertical", follow: thumb.follow };
  }, [template, rows, thumb, format]);
}
