import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type { AppSettings } from "../types/generated/AppSettings";
import type { AssetEntry } from "../types/generated/AssetEntry";
import type { CheckIssue } from "../types/generated/CheckIssue";
import type { CsvImport } from "../types/generated/CsvImport";
import type { ExportJob } from "../types/generated/ExportJob";
import type { ImageMatch } from "../types/generated/ImageMatch";
import type { Template } from "../types/generated/Template";
import type { ThumbnailChecks } from "../types/generated/ThumbnailChecks";

export type Row = Record<string, string>;

/**
 * The template without its thumbnail design, for everything that only makes the video. The design is large (hundreds
 * of elements) and rides along with the template, so leaving it out keeps previews and checks light.
 */
const videoOnly = (t: Template): Template => (t.thumbnail ? { ...t, thumbnail: undefined } : t);

export interface AppInfo {
  version: string;
  libraryDir: string;
  exportDir: string;
  paths: { builtinAssets: string };
  ffmpeg: unknown | null;
}

export const api = {
  appInfo: () => invoke<AppInfo>("get_app_info"),
  templates: () => invoke<Template[]>("list_templates"),
  /** The templates laid out for a canvas size (one design, any format). */
  fitTemplates: async (templates: Template[], width: number, height: number) => {
    const fitted = await invoke<Template[]>("fit_templates", { templates: templates.map(videoOnly), width, height });
    // A thumbnail does not depend on the video's size, so it is put back as it was.
    return fitted.map((t, i) => (templates[i]?.thumbnail ? { ...t, thumbnail: templates[i]!.thumbnail } : t));
  },
  saveTemplate: (template: Template) => invoke<Template>("save_template", { template }),
  duplicateTemplate: (id: string, name?: string) => invoke<Template>("duplicate_template", { id, name }),
  renameTemplate: (id: string, name: string) => invoke<Template>("rename_template", { id, name }),
  deleteTemplate: (id: string) => invoke<void>("delete_template", { id }),
  importTemplate: (path: string) => invoke<Template>("import_template", { path }),
  exportTemplate: (id: string, path: string) => invoke<void>("export_template", { id, path }),
  removeBackground: (path: string) => invoke<string>("remove_background", { path }),
  assets: () => invoke<AssetEntry[]>("list_assets"),
  fonts: () => invoke<string[]>("list_font_families"),
  parseCsv: (path: string) => invoke<CsvImport>("parse_csv_file", { path }),
  matchImages: (rows: Row[], folder: string) => invoke<ImageMatch[]>("match_row_images", { rows, folder }),
  exportVideo: (template: Template, rows: Row[], fileName?: string, outputDir?: string) => invoke<ExportJob>("export_video", { template: videoOnly(template), rows, fileName, outputDir }),
  getSettings: () => invoke<AppSettings>("get_settings"),
  setSettings: (settings: AppSettings) => invoke<AppInfo>("set_settings", { settings }),
  allowFile: (path: string) => invoke<void>("allow_asset_file", { path }),
  filesExist: (paths: string[]) => invoke<boolean[]>("files_exist", { paths }),
  exportBatch: (template: Template, rows: Row[], imagesDir?: string, fileName?: string, outputDir?: string) =>
    invoke<ExportJob[]>("export_batch", { template: videoOnly(template), rows, imagesDir, fileName, outputDir }),
  jobs: () => invoke<ExportJob[]>("list_export_jobs"),
  cancelJob: (id: string) => invoke<void>("cancel_export_job", { id }),
  clearJobs: () => invoke<void>("clear_finished_jobs"),
  reveal: (path: string) => invoke<void>("open_path", { path, reveal: true }),
  /** Everything to know before exporting: problems the user can still fix, errors first. */
  checkExport: (template: Template, rows: Row[], imagesDir?: string, outputDir?: string) => invoke<CheckIssue[]>("check_export", { template: videoOnly(template), rows, imagesDir, outputDir }),
  checkThumbnail: (thumbnail: ThumbnailArgs) => invoke<ThumbnailChecks>("check_thumbnail_request", { request: thumbnail }),
  /** What the user changed on the video (font, colours, background) that the thumbnail can follow. */
  thumbnailFollows: (template: Template) => invoke<string[]>("thumbnail_follows", { template }),
  onJob: (fn: (job: ExportJob) => void) => listen<ExportJob>("export-job", (e) => fn(e.payload)),
  onMenu: (fn: (id: string) => void) => listen<string>("menu-action", (e) => fn(e.payload)),
  onLibrary: (fn: () => void) => listen("library-changed", fn),
};

/** Decoded RGBA preview frame. */
export interface PreviewFrame {
  width: number;
  height: number;
  pixels: Uint8ClampedArray<ArrayBuffer>;
}

/** Builds the video shown in the preview. Call after every change to the design or questions, before `renderFrame`. */
export const preparePreview = (template: Template, rows: Row[]) => invoke<void>("prepare_preview", { template: videoOnly(template), rows });

export async function renderFrame(timeMs: number, scale: number, fast = false): Promise<PreviewFrame> {
  const buf = await invoke<ArrayBuffer>("render_timeline_frame", { request: { timeMs, scale, fast } });
  const head = new DataView(buf, 0, 8);
  return {
    width: head.getUint32(0, true),
    height: head.getUint32(4, true),
    pixels: new Uint8ClampedArray(buf, 8),
  };
}

/** One-off frame of a design that does not disturb the preview (template thumbnails). */
export async function renderTemplateFrame(template: Template, rows: Row[], timeMs: number, scale: number): Promise<PreviewFrame> {
  const buf = await invoke<ArrayBuffer>("render_template_frame", { template: videoOnly(template), rows, request: { timeMs, scale, fast: false } });
  const head = new DataView(buf, 0, 8);
  return { width: head.getUint32(0, true), height: head.getUint32(4, true), pixels: new Uint8ClampedArray(buf, 8) };
}

/** What a thumbnail is made from: the design, the video's questions, which of them fill the photo slots, and the typed text. */
export interface ThumbnailArgs {
  template: Template;
  rows: Row[];
  picks: number[];
  /** The headline, and the positions (from 0) of its words that stand out. */
  title: string;
  highlight: number[];
  /** Reels / Shorts shape (1080×1920) instead of the long-video one (1920×1080). */
  vertical: boolean;
  /** Apply the font and colours the user changed on the video. */
  follow: boolean;
}

/** Draws a template's thumbnail (`scale` 1 = full size). Empty photo slots are hatched when `placeholders` is set. */
export async function renderThumbnail(thumbnail: ThumbnailArgs, scale: number, placeholders: boolean): Promise<PreviewFrame> {
  const buf = await invoke<ArrayBuffer>("render_thumbnail", { request: { thumbnail, scale, placeholders } });
  const head = new DataView(buf, 0, 8);
  return { width: head.getUint32(0, true), height: head.getUint32(4, true), pixels: new Uint8ClampedArray(buf, 8) };
}

/** Saves the thumbnail as a JPEG and resolves to its path. */
export const exportThumbnail = (thumbnail: ThumbnailArgs, fileName?: string, outputDir?: string) =>
  invoke<string>("export_thumbnail", { request: { thumbnail, fileName, outputDir } });

/** Mixes the video's soundtrack exactly like export; resolves to a playable URL, or null when silent. */
export async function previewAudioUrl(template: Template, rows: Row[]): Promise<string | null> {
  const path = await invoke<string | null>("render_preview_audio", { request: { template: videoOnly(template), rows } });
  return path ? convertFileSrc(path) : null;
}

export const fileUrl = (absPath: string) => convertFileSrc(absPath);

export async function pickFile(name: string, extensions: string[]): Promise<string | null> {
  const r = await open({ multiple: false, filters: [{ name, extensions }] });
  return typeof r === "string" ? r : null;
}

export async function pickFolder(): Promise<string | null> {
  const r = await open({ directory: true, multiple: false });
  return typeof r === "string" ? r : null;
}
