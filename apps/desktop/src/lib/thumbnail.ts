/** Helpers for the thumbnail generator. The design itself lives in the template (`template.thumbnail`). */
import type { Template } from "../types/generated/Template";
import type { ThumbnailDesign } from "../types/generated/ThumbnailDesign";
import type { Row } from "./ipc";
import type { VideoFormat } from "./format";

/** Whether a template has a thumbnail style. */
export const hasThumbnail = (t: Pick<Template, "thumbnail">): t is { thumbnail: ThumbnailDesign } => t.thumbnail !== undefined;

/** The shape and size of the thumbnail for a video format, with where it is meant to be used. */
export const THUMBNAIL_SIZES: Record<VideoFormat, { width: number; height: number; use: string }> = {
  horizontal: { width: 1920, height: 1080, use: "YouTube" },
  vertical: { width: 1080, height: 1920, use: "Reels, Shorts and TikTok" },
};

/** The questions whose photos fill the thumbnail's slots: the first ones that have a photo. */
export const autoPicks = (rows: Row[], slots: number): number[] =>
  rows.flatMap((r, i) => (r.image ? [i] : [])).slice(0, slots);

/** The user's picks where they still point at a question with a photo, otherwise the automatic ones. */
export function slotPicks(rows: Row[], picks: number[] | null, slots: number): number[] {
  const valid = (picks ?? []).filter((i) => i >= 0 && i < rows.length && rows[i]?.image);
  return picks && valid.length === picks.length ? valid.slice(0, slots) : autoPicks(rows, slots);
}

/** The words of a title, as the thumbnail splits them (on spaces). */
export const titleWords = (title: string): string[] => title.split(/\s+/).filter(Boolean);

/** Which words stand out when the user has not chosen: the ones with a number in them ("1%", "99%", "3"). */
export const autoHighlight = (title: string): number[] => titleWords(title).flatMap((w, i) => (/\d/.test(w) ? [i] : []));

/** The highlighted words that still exist in the title. */
export const validHighlight = (title: string, chosen: number[] | null): number[] => {
  const n = titleWords(title).length;
  return chosen ? chosen.filter((i) => i < n) : autoHighlight(title);
};
