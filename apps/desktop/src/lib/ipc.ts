import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type { AppSettings } from "../types/generated/AppSettings";
import type { AssetEntry } from "../types/generated/AssetEntry";
import type { CsvImport } from "../types/generated/CsvImport";
import type { ExportJob } from "../types/generated/ExportJob";
import type { ImageMatch } from "../types/generated/ImageMatch";
import type { Template } from "../types/generated/Template";

export type Row = Record<string, string>;

export interface AppInfo {
  version: string;
  libraryDir: string;
  exportDir: string;
  paths: { builtinAssets: string };
  ffmpeg: unknown | null;
}

export const isTauri = () => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const api = {
  appInfo: () => invoke<AppInfo>("get_app_info"),
  templates: () => invoke<Template[]>("list_templates"),
  /** The templates laid out for a canvas size (one design, any format). */
  fitTemplates: (templates: Template[], width: number, height: number) => invoke<Template[]>("fit_templates", { templates, width, height }),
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
  exportVideo: (template: Template, rows: Row[], fileName?: string, outputDir?: string) => invoke<ExportJob>("export_video", { template, rows, fileName, outputDir }),
  getSettings: () => invoke<AppSettings>("get_settings"),
  setSettings: (settings: AppSettings) => invoke<AppInfo>("set_settings", { settings }),
  allowFile: (path: string) => invoke<void>("allow_asset_file", { path }),
  filesExist: (paths: string[]) => invoke<boolean[]>("files_exist", { paths }),
  exportBatch: (template: Template, rows: Row[], imagesDir?: string, fileName?: string, outputDir?: string) =>
    invoke<ExportJob[]>("export_batch", { template, rows, imagesDir, fileName, outputDir }),
  jobs: () => invoke<ExportJob[]>("list_export_jobs"),
  cancelJob: (id: string) => invoke<void>("cancel_export_job", { id }),
  clearJobs: () => invoke<void>("clear_finished_jobs"),
  reveal: (path: string) => invoke<void>("open_path", { path, reveal: true }),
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
export const preparePreview = (template: Template, rows: Row[]) => invoke<void>("prepare_preview", { template, rows });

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
  const buf = await invoke<ArrayBuffer>("render_template_frame", { template, rows, request: { timeMs, scale, fast: false } });
  const head = new DataView(buf, 0, 8);
  return { width: head.getUint32(0, true), height: head.getUint32(4, true), pixels: new Uint8ClampedArray(buf, 8) };
}

/** Mixes the video's soundtrack exactly like export; resolves to a playable URL, or null when silent. */
export async function previewAudioUrl(template: Template, rows: Row[]): Promise<string | null> {
  const path = await invoke<string | null>("render_preview_audio", { request: { template, rows } });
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
