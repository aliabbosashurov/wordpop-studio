import { produce } from "immer";
import { create } from "zustand";
import { api, type AppInfo, type Row } from "./lib/ipc";
import { sceneStartMs, settledTime } from "./lib/design";
import type { AssetEntry } from "./types/generated/AssetEntry";
import type { ExportJob } from "./types/generated/ExportJob";
import type { Template } from "./types/generated/Template";

export const DEFAULT_ROW: Row = {
  word: "Pencil",
  pronunciation: "/ˈpensəl/",
  definition: "A tool used for writing or drawing.",
};

/** A restorable state of the design and its questions. */
interface Snapshot {
  template: Template | null;
  rows: Row[];
  active: number;
}

const HISTORY_LIMIT = 200;
/** Rapid changes (dragging a slider, typing) fold into one undo step. */
const COALESCE_MS = 800;
let past: Snapshot[] = [];
let future: Snapshot[] = [];
let lastPush = 0;
let lastFold = false;

export type Modal = null | "templates" | "batch" | "save" | "json" | "export";

const NAME_KEY = "wordpop.export.name";
const loadName = () => {
  try {
    return localStorage.getItem(NAME_KEY) ?? "";
  } catch {
    return "";
  }
};

interface Toast {
  id: number;
  text: string;
  tone: "info" | "error";
}

interface Studio {
  ready: boolean;
  info: AppInfo | null;
  templates: Template[];
  assets: AssetEntry[];
  fonts: string[];
  /** The design being edited (a working copy, never a built-in itself). */
  template: Template | null;
  /** Id of the stored template this design started from. */
  sourceId: string | null;
  dirty: boolean;
  /** The questions of the video, in order. */
  rows: Row[];
  /** Index of the question being edited. */
  active: number;
  /** Shortcut for `rows[active]`. */
  row: Row;
  time: number;
  playing: boolean;
  modal: Modal;
  canUndo: boolean;
  canRedo: boolean;
  jobs: ExportJob[];
  toasts: Toast[];
  /** Where finished videos go and what they are called. An empty name means "named after the first word". */
  output: { dir: string; name: string };

  boot(): Promise<void>;
  refreshTemplates(): Promise<void>;
  openTemplate(t: Template): void;
  edit(fn: (draft: Template) => void): void;
  /** Replaces the whole design and its questions (used by "From JSON"). */
  loadJob(template: Template, rows: Row[]): void;
  undo(): void;
  redo(): void;
  setRow(patch: Row): void;
  selectRow(i: number): void;
  addRow(): void;
  removeRow(i: number): void;
  setTime(ms: number): void;
  seek(kind: "question" | "answer", play?: boolean, index?: number): void;
  setPlaying(p: boolean): void;
  setModal(m: Modal): void;
  /** Changes the export folder (remembered between launches) and/or the file name. */
  setOutput(patch: Partial<Studio["output"]>): Promise<void>;
  upsertJob(job: ExportJob): void;
  notify(text: string, tone?: Toast["tone"]): void;
  dismiss(id: number): void;
  saveAs(name: string): Promise<void>;
  saveOver(): Promise<void>;
}

const BLANK_ROW: Row = { word: "", pronunciation: "" };
let toastId = 0;

const clone = <T,>(v: T): T => structuredClone(v);

export const useStudio = create<Studio>((set, get) => {
  /** Records the current state before a change. `fold` merges quick successive changes. */
  const record = (fold = false) => {
    const { template, rows, active } = get();
    const now = Date.now();
    if (!(fold && lastFold && past.length && now - lastPush < COALESCE_MS)) {
      past.push({ template, rows, active });
      if (past.length > HISTORY_LIMIT) past.shift();
    }
    lastPush = now;
    lastFold = fold;
    future = [];
    set({ canUndo: true, canRedo: false });
  };
  const restore = (snap: Snapshot) => set({ template: snap.template, rows: snap.rows, active: snap.active, row: snap.rows[snap.active] ?? snap.rows[0]!, dirty: true, canUndo: past.length > 0, canRedo: future.length > 0 });
  return {
  ready: false,
  info: null,
  templates: [],
  assets: [],
  fonts: [],
  template: null,
  sourceId: null,
  dirty: false,
  rows: [{ ...DEFAULT_ROW }],
  active: 0,
  row: { ...DEFAULT_ROW },
  time: 0,
  playing: false,
  modal: null,
  canUndo: false,
  canRedo: false,
  jobs: [],
  toasts: [],
  output: { dir: "", name: loadName() },

  async boot() {
    const [info, templates, assets, fonts, jobs] = await Promise.all([api.appInfo(), api.templates(), api.assets(), api.fonts(), api.jobs()]);
    set({ info, templates, assets, fonts, jobs, output: { ...get().output, dir: info.exportDir } });
    api.onJob((job) => get().upsertJob(job));
    api.onLibrary(() => void api.assets().then((a) => set({ assets: a })));

    // Every launch starts fresh: nothing from earlier sessions is restored.
    try {
      localStorage.removeItem("wordpop.draft.v2");
      localStorage.removeItem("wordpop.draft.v1");
    } catch {
      /* storage unavailable */
    }
    if (templates[0]) get().openTemplate(templates[0]);
    set({ ready: true });
    get().seek("question");
  },

  async refreshTemplates() {
    set({ templates: await api.templates() });
  },

  openTemplate(t) {
    past = [];
    future = [];
    set({ canUndo: false, canRedo: false });
    set({ template: clone(t), sourceId: t.id, dirty: false, modal: null, playing: false });
    get().seek("question");
  },

  edit(fn) {
    const cur = get().template;
    if (!cur) return;
    record(true);
    set({ template: produce(cur, fn), dirty: true });
  },

  loadJob(template, rows) {
    record();
    const list = rows.length ? rows : [{ ...DEFAULT_ROW }];
    set({ template: clone(template), sourceId: null, dirty: true, rows: list, active: 0, row: list[0]!, modal: null, playing: false });
    get().seek("question", false, 0);
  },

  undo() {
    const snap = past.pop();
    if (!snap) return;
    lastFold = false;
    const { template, rows, active } = get();
    future.push({ template, rows, active });
    restore(snap);
  },

  redo() {
    const snap = future.pop();
    if (!snap) return;
    lastFold = false;
    const { template, rows, active } = get();
    past.push({ template, rows, active });
    restore(snap);
  },

  setRow(patch) {
    const { rows, active } = get();
    record(true);
    const next = rows.map((r, i) => (i === active ? { ...r, ...patch } : r));
    set({ rows: next, row: next[active]! });
  },

  selectRow(i) {
    const { rows } = get();
    const active = Math.min(Math.max(i, 0), rows.length - 1);
    set({ active, row: rows[active]! });
    get().seek("question", false, active);
  },

  addRow() {
    record();
    const rows = [...get().rows, { ...BLANK_ROW }];
    set({ rows });
    get().selectRow(rows.length - 1);
  },

  removeRow(i) {
    const { rows, active } = get();
    if (rows.length <= 1) return;
    record();
    const next = rows.filter((_, k) => k !== i);
    const a = Math.min(i < active ? active - 1 : active, next.length - 1);
    set({ rows: next, active: a, row: next[a]! });
    get().seek("question", false, a);
  },

  setTime: (time) => set({ time }),

  seek(kind, play = false, index) {
    const t = get().template;
    if (!t) return;
    const i = index ?? get().active;
    set({ time: play ? sceneStartMs(t, kind, i) : settledTime(t, kind, i), playing: play });
  },

  setPlaying: (playing) => set({ playing }),
  setModal: (modal) => set({ modal }),

  async setOutput(patch) {
    const prev = get().output;
    const next = { ...prev, ...patch };
    set({ output: next });
    if (patch.name !== undefined) {
      try {
        localStorage.setItem(NAME_KEY, next.name);
      } catch {
        /* storage unavailable */
      }
    }
    if (patch.dir !== undefined && patch.dir !== prev.dir) {
      try {
        const settings = await api.getSettings();
        const info = await api.setSettings({ ...settings, exportDir: patch.dir });
        set({ info, output: { ...get().output, dir: info.exportDir } });
      } catch (e) {
        set({ output: { ...get().output, dir: prev.dir } });
        get().notify(String(e), "error");
      }
    }
  },

  upsertJob(job) {
    set((s) => ({ jobs: s.jobs.some((j) => j.id === job.id) ? s.jobs.map((j) => (j.id === job.id ? job : j)) : [...s.jobs, job] }));
    if (job.state.type === "done") get().notify(`Exported “${job.projectName}”`);
    if (job.state.type === "failed") get().notify(job.state.error, "error");
  },

  notify(text, tone = "info") {
    const id = ++toastId;
    set((s) => ({ toasts: [...s.toasts, { id, text, tone }] }));
    setTimeout(() => get().dismiss(id), tone === "error" ? 8000 : 3500);
  },
  dismiss: (id) => set((s) => ({ toasts: s.toasts.filter((t) => t.id !== id) })),

  async saveAs(name) {
    const cur = get().template;
    if (!cur) return;
    const saved = await api.saveTemplate({ ...clone(cur), id: `user.${crypto.randomUUID()}`, name: name.trim() || "My template", builtin: false });
    await get().refreshTemplates();
    set({ template: clone(saved), sourceId: saved.id, dirty: false, modal: null });
    get().notify(`Saved template “${saved.name}”`);
  },

  async saveOver() {
    const { template, sourceId, templates } = get();
    const src = templates.find((t) => t.id === sourceId);
    if (!template || !src || src.builtin) return;
    const saved = await api.saveTemplate({ ...clone(template), id: src.id, name: src.name, builtin: false });
    await get().refreshTemplates();
    set({ template: clone(saved), dirty: false, modal: null });
    get().notify(`Updated “${saved.name}”`);
  },
};
});
