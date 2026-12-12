/**
 * The two video shapes the app makes. A template is stored once and laid out for either
 * (the layout is computed in Rust, `fit_templates`), so a format is just a canvas size.
 */
import type { Template } from "../types/generated/Template";

export type VideoFormat = "vertical" | "horizontal";

export interface FormatInfo {
  id: VideoFormat;
  name: string;
  ratio: string;
  /** How the shape is written in JSON. */
  code: "9x16" | "16x9";
  width: number;
  height: number;
}

export const FORMATS: Record<VideoFormat, FormatInfo> = {
  vertical: { id: "vertical", name: "Vertical", ratio: "9:16", code: "9x16", width: 1080, height: 1920 },
  horizontal: { id: "horizontal", name: "Horizontal", ratio: "16:9", code: "16x9", width: 1920, height: 1080 },
};

export const FORMAT_LIST: FormatInfo[] = [FORMATS.vertical, FORMATS.horizontal];

/** Which format a canvas belongs to: wide canvases are horizontal, everything else vertical. */
export const formatOf = (t: Pick<Template, "canvas">): VideoFormat => (t.canvas.width > t.canvas.height * 1.2 ? "horizontal" : "vertical");

/** JSON accepts exactly "9x16" and "16x9". */
export const parseFormat = (input: unknown): VideoFormat | undefined => (input === "9x16" ? "vertical" : input === "16x9" ? "horizontal" : undefined);
