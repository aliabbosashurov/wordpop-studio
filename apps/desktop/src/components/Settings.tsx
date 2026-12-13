import { Clapperboard, FolderOpen, ImageIcon, Monitor, Moon, Palette, Plus, RotateCcw, Save, Sun, Trash2, type LucideIcon } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { pickFolder } from "../lib/ipc";
import { DEFAULTS, parseLines, type ListKind } from "../lib/suggestions";
import { applyMode, loadMode, type Mode } from "../lib/theme";
import { useStudio, type SettingsSection } from "../store";
import { Segmented } from "./controls";
import { Modal } from "./Templates";

const SECTIONS: { id: SettingsSection; label: string; icon: LucideIcon; title: string; about: string }[] = [
  { id: "appearance", label: "Appearance", icon: Palette, title: "Appearance", about: "How WordPop Studio looks." },
  { id: "saving", label: "Saving", icon: Save, title: "Saving", about: "Where finished videos and thumbnails go." },
  { id: "thumbnailTitles", label: "Thumbnail titles", icon: ImageIcon, title: "Thumbnail titles", about: "Headlines you reuse. In the thumbnail dialog, the lamp button lists them." },
  { id: "videoTitles", label: "Video titles", icon: Clapperboard, title: "Video titles", about: "The question text shown in your videos. In the Title section of a video, the lamp button lists them." },
];

/** A page of Settings: a heading and its content. */
function Page({ title, about, children }: { title: string; about: string; children: React.ReactNode }) {
  return (
    <div className="mx-auto flex h-full w-full max-w-[640px] flex-col px-8 py-8">
      <h3 className="text-[20px] font-medium">{title}</h3>
      <p className="mb-6 mt-1 text-ink-400">{about}</p>
      {children}
    </div>
  );
}

function Appearance() {
  const [mode, setMode] = useState<Mode>(loadMode);
  const option = (value: Mode, label: string, icon: React.ReactNode) => ({ value, label: <span className="flex items-center justify-center gap-2">{icon}{label}</span> });
  return (
    <div className="space-y-2">
      <p className="text-[12px] text-ink-300">Theme</p>
      <Segmented label="Theme" value={mode} onChange={(m) => (applyMode(m), setMode(m))} options={[option("auto", "Automatic", <Monitor size={14} />), option("light", "Light", <Sun size={14} />), option("dark", "Dark", <Moon size={14} />)]} />
      <p className="text-[12px] text-ink-400">Automatic follows the macOS appearance and changes with it.</p>
    </div>
  );
}

function Saving() {
  const { output, setOutput } = useStudio();
  const choose = async () => {
    const f = await pickFolder();
    if (f) await setOutput({ dir: f });
  };
  return (
    <div className="space-y-2">
      <p className="text-[12px] text-ink-300">Save videos and thumbnails to</p>
      <button className="btn w-full justify-start" onClick={choose} title={output.dir}>
        <FolderOpen size={16} />
        <span className="truncate">{output.dir || "Choose Folder…"}</span>
      </button>
      <p className="text-[12px] text-ink-400">The folder is remembered between launches. An existing file is never overwritten.</p>
    </div>
  );
}

/** One sentence per row, each with its own delete button, and a button to add one. Pasting several lines into a row makes a row of each. */
function SentenceList({ kind, placeholder }: { kind: ListKind; placeholder: string }) {
  const saved = useStudio((s) => s.suggestions[kind]);
  const setSuggestions = useStudio((s) => s.setSuggestions);
  // The rows being edited, including a blank one just added; only the filled ones are saved.
  const [rows, setRows] = useState<string[]>(saved);
  const focus = useRef<number | null>(null);
  const list = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (focus.current === null) return;
    list.current?.querySelectorAll("input")[focus.current]?.focus();
    focus.current = null;
  });
  const commit = (next: string[]) => {
    setRows(next);
    setSuggestions(kind, next.map((r) => r.replace(/\s+/g, " ").trim()).filter(Boolean));
  };
  const add = () => {
    focus.current = rows.length;
    setRows([...rows, ""]);
    requestAnimationFrame(() => list.current?.scrollTo({ top: list.current.scrollHeight }));
  };
  const paste = (i: number, e: React.ClipboardEvent<HTMLInputElement>) => {
    const lines = parseLines(e.clipboardData.getData("text"));
    if (lines.length < 2) return;
    e.preventDefault();
    commit([...rows.slice(0, i), ...lines, ...rows.slice(i + 1)]);
  };
  return (
    <div className="flex min-h-0 flex-1 flex-col">
      <div className="mb-3 flex items-center justify-between">
        <span className="text-[12px] text-ink-400">{saved.length} saved</span>
        <button className="btn btn-primary" onClick={add}><Plus size={16} />Add</button>
      </div>
      <div ref={list} className="min-h-0 flex-1 space-y-2 overflow-y-auto pr-1">
        {rows.length === 0 && <p className="rounded-lg px-4 py-8 text-center text-ink-400 ring-1 ring-line">Nothing here yet. Press Add, or paste several lines into a row to add them all.</p>}
        {rows.map((r, i) => (
          <div key={i} className="flex items-center gap-2">
            <input
              className="field"
              value={r}
              placeholder={placeholder}
              aria-label={`Sentence ${i + 1}`}
              onChange={(e) => commit(rows.map((x, k) => (k === i ? e.target.value : x)))}
              onPaste={(e) => paste(i, e)}
              onBlur={() => r.trim() === "" && rows.length > 0 && setRows((cur) => cur.filter((x, k) => k !== i || x.trim() !== ""))}
            />
            <button className="btn btn-ghost !px-2 hover:!text-red-400" title="Delete" aria-label={`Delete sentence ${i + 1}`} onMouseDown={(e) => e.preventDefault()} onClick={() => commit(rows.filter((_, k) => k !== i))}>
              <Trash2 size={16} />
            </button>
          </div>
        ))}
      </div>
      <div className="mt-4 flex justify-end">
        <button className="btn btn-ghost" onClick={() => window.confirm("Replace the list with the examples?") && commit(DEFAULTS[kind])}>
          <RotateCcw size={16} />Restore the examples
        </button>
      </div>
    </div>
  );
}

/** App-wide preferences, in pages chosen from a menu on the left. */
export function SettingsDialog() {
  const { setModal, settingsSection } = useStudio();
  const [section, setSection] = useState<SettingsSection>(settingsSection);
  const current = SECTIONS.find((s) => s.id === section)!;
  return (
    <Modal large bare title="Settings" onClose={() => setModal(null)}>
      <nav aria-label="Settings" className="w-[220px] shrink-0 space-y-1 overflow-y-auto rounded-bl-2xl border-r border-line bg-ink-900 p-3">
        {SECTIONS.map(({ id, label, icon: Icon }) => (
          <button key={id} aria-current={id === section ? "page" : undefined} onClick={() => setSection(id)} className={`flex h-10 w-full items-center gap-3 rounded-lg px-3 text-left text-[13px] transition-colors ${id === section ? "bg-ink-700 font-medium text-fg" : "text-ink-300 hover:bg-ink-800 hover:text-fg"}`}>
            <Icon size={16} />
            {label}
          </button>
        ))}
      </nav>
      <div className="min-w-0 flex-1 overflow-y-auto">
        <Page key={section} title={current.title} about={current.about}>
          {section === "appearance" && <Appearance />}
          {section === "saving" && <Saving />}
          {section === "thumbnailTitles" && <SentenceList kind="thumbnailTitles" placeholder="e.g. Only 1% can beat this quiz!" />}
          {section === "videoTitles" && <SentenceList kind="videoTitles" placeholder="e.g. What is this called?" />}
        </Page>
      </div>
    </Modal>
  );
}
