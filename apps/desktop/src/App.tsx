import { Braces, ChevronDown, Download, ImageIcon, Layers, Plus, Redo2, Rows3, Save, Settings, Undo2 } from "lucide-react";
import { useCallback, useEffect, useRef, useState, type ReactNode } from "react";
import { BatchDialog } from "./components/Batch";
import { JsonDialog } from "./components/JsonImport";
import { ExportDialog } from "./components/Output";
import { Panels } from "./components/Panels";
import { SettingsDialog } from "./components/Settings";
import { Preview } from "./components/Preview";
import { ThumbnailDialog } from "./components/Thumbnail";
import { SaveTemplateDialog, TemplateGallery } from "./components/Templates";
import { ExportTray, Toasts } from "./components/Tray";
import logo from "./assets/logo.svg";
import { api } from "./lib/ipc";
import { useStudio } from "./store";

/** A small popover menu. Closes on outside click or Escape. */
function Menu({ label, icon, items }: { label: string; icon: ReactNode; items: { icon: ReactNode; label: string; hint?: string; onClick: () => void }[] }) {
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const down = (e: MouseEvent) => !ref.current?.contains(e.target as Node) && setOpen(false);
    const key = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    window.addEventListener("mousedown", down);
    window.addEventListener("keydown", key);
    return () => {
      window.removeEventListener("mousedown", down);
      window.removeEventListener("keydown", key);
    };
  }, [open]);
  return (
    <div ref={ref} className="relative">
      <button className="btn" onClick={() => setOpen(!open)} aria-haspopup="menu" aria-expanded={open}>
        {icon}
        {label}
        <ChevronDown size={16} className={`transition-transform ${open ? "rotate-180" : ""}`} />
      </button>
      {open && (
        <div role="menu" className="rise absolute right-0 top-full z-30 mt-2 w-56 rounded-xl bg-ink-850 p-1 shadow-float ring-1 ring-line">
          {items.map((it) => (
            <button key={it.label} role="menuitem" className="flex h-8 w-full items-center gap-3 rounded-md px-3 text-left text-[13px] transition-colors hover:bg-ink-800" onClick={() => (setOpen(false), it.onClick())}>
              <span className="text-ink-300">{it.icon}</span>
              <span className="flex-1">{it.label}</span>
              {it.hint && <kbd className="min-w-6 rounded-[4px] bg-ink-800 px-1 text-center font-mono text-[12px] leading-5 text-ink-300 ring-1 ring-line">{it.hint}</kbd>}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}

/** Asks where to save and what to call the video, then exports the design with all of its questions. */
const exportCurrent = () => useStudio.getState().setModal("export");

const isTextField = (el: EventTarget | null) =>
  el instanceof HTMLElement && (el.tagName === "INPUT" || el.tagName === "TEXTAREA" || el.tagName === "SELECT" || el.isContentEditable);

/** Menu bar commands and the Space shortcut. */
function useCommands() {
  useEffect(() => {
    const st = () => useStudio.getState();
    const unlisten = api.onMenu((id) => {
      const s = st();
      switch (id) {
        case "export": return exportCurrent();
        case "thumbnail": return s.setModal("thumbnail");
        case "settings": return s.openSettings();
        case "from-json": return s.setModal("json");
        case "batch": return s.setModal("batch");
        case "save-template": return s.setModal("save");
        case "undo": return isTextField(document.activeElement) ? void document.execCommand("undo") : s.undo();
        case "redo": return isTextField(document.activeElement) ? void document.execCommand("redo") : s.redo();
        case "view-question": return s.seek("question");
        case "view-answer": return s.seek("answer");
        case "play": return s.setPlaying(!s.playing);
      }
    });
    const key = (e: KeyboardEvent) => {
      // Space plays and pauses, unless it is typing or pressing a focused control.
      if (e.code !== "Space" || e.metaKey || e.ctrlKey || e.altKey) return;
      const t = e.target;
      if (isTextField(t) || (t instanceof HTMLElement && (t.tagName === "BUTTON" || t.getAttribute("role") === "switch"))) return;
      if (st().modal) return;
      e.preventDefault();
      st().setPlaying(!st().playing);
    };
    window.addEventListener("keydown", key);
    return () => {
      window.removeEventListener("keydown", key);
      void unlisten.then((f) => f());
    };
  }, []);
}

function TopBar() {
  const { template, sourceId, templates, dirty, setModal, canUndo, canRedo, undo, redo } = useStudio();
  const src = templates.find((t) => t.id === sourceId);
  return (
    <header data-tauri-drag-region className="fixed inset-x-0 top-0 z-20 flex h-14 items-center gap-3 border-b border-line bg-ink-900 pl-[88px] pr-4">
      <div data-tauri-drag-region className="flex items-center gap-2.5 text-[16px] leading-none">
        <img src={logo} alt="" width={22} height={22} draggable={false} className="pointer-events-none h-[22px] w-[22px] shrink-0" />
        <span className="flex items-baseline gap-2">
          <span className="font-medium">WordPop</span>
          <span className="text-ink-400">Studio</span>
        </span>
      </div>
      <button className="btn btn-ghost ml-4" onClick={() => setModal("templates")}>
        <Layers size={16} className="text-ink-300" />
        <span className="max-w-[200px] truncate">{template?.name ?? "Templates"}</span>
        {dirty && (
          <>
            <span className="h-2 w-2 rounded-full bg-brand-500" title="Unsaved changes" aria-hidden />
            <span className="sr-only">Unsaved changes</span>
          </>
        )}
      </button>
      <div data-tauri-drag-region className="flex-1" />
      <button className="btn btn-ghost !px-2 disabled:opacity-30" onClick={undo} disabled={!canUndo} title="Undo (⌘Z)" aria-label="Undo"><Undo2 size={16} /></button>
      <button className="btn btn-ghost !px-2 disabled:opacity-30" onClick={redo} disabled={!canRedo} title="Redo (⇧⌘Z)" aria-label="Redo"><Redo2 size={16} /></button>
      <button className="btn btn-ghost !px-2" onClick={() => useStudio.getState().openSettings()} title="Settings (⌘,)" aria-label="Settings"><Settings size={16} /></button>
      <Menu
        label="Create"
        icon={<Plus size={16} />}
        items={[
          { icon: <Save size={16} />, label: src && !src.builtin ? "Save Template" : "Save as Template", hint: "⌘S", onClick: () => setModal("save") },
          { icon: <Braces size={16} />, label: "From JSON", hint: "⌘J", onClick: () => setModal("json") },
          { icon: <Rows3 size={16} />, label: "Batch from CSV", hint: "⇧⌘B", onClick: () => setModal("batch") },
          { icon: <ImageIcon size={16} />, label: "Thumbnail", hint: "⌘T", onClick: () => setModal("thumbnail") },
        ]}
      />
      <button className="btn" title="Create Thumbnail (⌘T)" onClick={() => setModal("thumbnail")}><ImageIcon size={16} />Thumbnail</button>
      <button className="btn btn-primary" title="Export Video (⌘E)" onClick={exportCurrent}><Download size={16} />Export Video</button>
    </header>
  );
}

const PANEL_KEY = "wordpop.panel.width";
const PANEL_MIN = 320;

function usePanelWidth() {
  const [width, setWidth] = useState(() => {
    try {
      return Number(localStorage.getItem(PANEL_KEY)) || 440;
    } catch {
      return 440;
    }
  });
  const clamp = useCallback((w: number) => Math.round(Math.min(Math.max(w, PANEL_MIN), Math.min(760, window.innerWidth * 0.6))), []);
  const startDrag = (e: React.PointerEvent) => {
    e.preventDefault();
    const move = (ev: PointerEvent) => setWidth(clamp(window.innerWidth - ev.clientX));
    const up = (ev: PointerEvent) => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
      document.body.style.cursor = "";
      try {
        localStorage.setItem(PANEL_KEY, String(clamp(window.innerWidth - ev.clientX)));
      } catch { /* storage unavailable */ }
    };
    document.body.style.cursor = "col-resize";
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  };
  // Keep the panel inside the window when it shrinks.
  useEffect(() => {
    const onResize = () => setWidth((w) => clamp(w));
    window.addEventListener("resize", onResize);
    return () => window.removeEventListener("resize", onResize);
  }, [clamp]);
  return { width: clamp(width), startDrag, reset: () => setWidth(440), nudge: (d: number) => setWidth((w) => clamp(w + d)) };
}

export default function App() {
  useCommands();
  const panel = usePanelWidth();
  const { ready, boot, modal, template } = useStudio();
  useEffect(() => void boot().catch((e) => useStudio.getState().notify(String(e), "error")), [boot]);
  if (!ready || !template) return <div className="grid h-full place-items-center text-ink-400">Loading studio…</div>;
  return (
    <>
      <TopBar />
      <main className="grid h-full pt-14" style={{ gridTemplateColumns: `minmax(0,1fr) ${panel.width}px` }}>
        <Preview />
        <aside className="relative min-h-0 overflow-y-auto border-l border-line bg-ink-900">
          <div
            role="separator"
            aria-orientation="vertical"
            aria-label="Resize the settings panel"
            aria-valuenow={panel.width}
            tabIndex={0}
            onKeyDown={(e) => (e.key === "ArrowLeft" || e.key === "ArrowRight") && (e.preventDefault(), panel.nudge(e.key === "ArrowLeft" ? 24 : -24))}
            title="Drag to resize · double-click to reset"
            onPointerDown={panel.startDrag}
            onDoubleClick={panel.reset}
            className="fixed bottom-0 top-14 z-10 w-2 -translate-x-1 cursor-col-resize transition-colors hover:bg-brand-500/40 active:bg-brand-500/60"
            style={{ right: panel.width - 4 }}
          />
          <Panels />
          <div className="h-10" />
        </aside>
      </main>
      {modal === "templates" && <TemplateGallery />}
      {modal === "save" && <SaveTemplateDialog />}
      {modal === "batch" && <BatchDialog />}
      {modal === "json" && <JsonDialog />}
      {modal === "export" && <ExportDialog />}
      {modal === "thumbnail" && <ThumbnailDialog />}
      {modal === "settings" && <SettingsDialog />}
      <ExportTray />
      <Toasts />
    </>
  );
}
