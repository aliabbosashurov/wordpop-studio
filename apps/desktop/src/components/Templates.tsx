import { Copy, Download, FolderInput, ImageIcon, Pencil, Plus, Trash2, X } from "lucide-react";
import { useEffect, useId, useRef, useState } from "react";
import { settledTime } from "../lib/design";
import { FORMATS } from "../lib/format";
import { api, pickFile, renderTemplateFrame } from "../lib/ipc";
import { save } from "@tauri-apps/plugin-dialog";
import { hasThumbnail } from "../lib/thumbnail";
import { DEFAULT_ROW, useStudio } from "../store";
import type { Template } from "../types/generated/Template";
import { Segmented } from "./controls";
import { ThumbnailCanvas, useThumbnailArgs } from "./ThumbnailCanvas";

export function Modal({ title, onClose, children, wide, large, bare }: { title: string; onClose: () => void; children: React.ReactNode; wide?: boolean; large?: boolean; /** No padding and no scrolling of its own: the content lays itself out (Settings). */ bare?: boolean }) {
  const titleId = useId();
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const h = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", h);
    return () => window.removeEventListener("keydown", h);
  }, [onClose]);
  // Move focus into the dialog (unless a field already took it) and give it back on close.
  useEffect(() => {
    const before = document.activeElement as HTMLElement | null;
    if (!box.current?.contains(document.activeElement)) box.current?.querySelector<HTMLElement>("input, textarea, select, [data-primary], .modal-body button")?.focus();
    return () => before?.focus?.();
  }, []);
  // Tab stays inside the dialog.
  const trap = (e: React.KeyboardEvent) => {
    if (e.key !== "Tab" || !box.current) return;
    const items = [...box.current.querySelectorAll<HTMLElement>("button:not(:disabled), input, textarea, select, [tabindex]:not([tabindex='-1'])")];
    const [first, last] = [items[0], items[items.length - 1]];
    if (!first || !last) return;
    if (e.shiftKey && document.activeElement === first) (e.preventDefault(), last.focus());
    else if (!e.shiftKey && document.activeElement === last) (e.preventDefault(), first.focus());
  };
  return (
    <div className="fixed inset-0 z-40 grid place-items-center bg-black/60" onMouseDown={(e) => e.target === e.currentTarget && onClose()}>
      <div ref={box} role="dialog" aria-modal="true" aria-labelledby={titleId} onKeyDown={trap} className={`rise flex max-h-[86vh] flex-col rounded-2xl bg-ink-850 shadow-float ring-1 ring-line ${large ? "h-[min(760px,88vh)] w-[min(1080px,94vw)]" : wide ? "w-[880px]" : "w-[440px]"}`}>
        <header className="flex items-center justify-between border-b border-line px-6 py-4">
          <h2 id={titleId} className="text-[16px] font-medium">{title}</h2>
          <button className="btn btn-ghost !px-2" onClick={onClose} aria-label="Close" title="Close (Esc)"><X size={16} /></button>
        </header>
        <div className={`modal-body min-h-0 flex-1 ${bare ? "flex overflow-hidden" : "overflow-y-auto p-6"}`}>{children}</div>
      </div>
    </div>
  );
}

function Thumb({ template }: { template: Template }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    let live = true;
    renderTemplateFrame(template, [{ ...template.sample, ...DEFAULT_ROW }], settledTime(template, "question"), 0.4)
      .then((f) => {
        const c = ref.current;
        if (!live || !c) return;
        c.width = f.width;
        c.height = f.height;
        c.getContext("2d")?.putImageData(new ImageData(f.pixels, f.width, f.height), 0, 0);
      })
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, [template]);
  return <canvas ref={ref} className="h-full w-full object-cover" />;
}

/** How a template's thumbnail looks with the current video's photos, or a note that it has none yet. */
function ThumbPreview({ template }: { template: Template }) {
  const args = useThumbnailArgs(template);
  if (!args) return <span className="grid h-full w-full place-items-center bg-ink-850 px-3 text-center text-[12px] text-ink-400">No thumbnail style yet</span>;
  return <ThumbnailCanvas args={args} scale={0.3} placeholders={false} className="h-full w-full object-cover" />;
}

export function TemplateGallery() {
  const { templates, sourceId, openTemplate, setModal, refreshTemplates, notify, format, galleryThumbs, setGalleryThumbs, rows } = useStudio();
  // The gallery shows every design the way it will look in the chosen format.
  const info = FORMATS[format ?? "vertical"];
  const [shown, setShown] = useState<Template[]>(templates);
  useEffect(() => {
    if (!format) return setShown(templates);
    let live = true;
    api.fitTemplates(templates, info.width, info.height).then((r) => live && setShown(r)).catch(() => live && setShown(templates));
    return () => {
      live = false;
    };
  }, [templates, format, info.width, info.height]);
  const ratio = `${info.width} / ${info.height}`;
  const withThumbs = templates.filter(hasThumbnail).length;
  // In the thumbnail view the designs that have one come first.
  const listed = galleryThumbs ? [...templates].sort((a, b) => Number(hasThumbnail(b)) - Number(hasThumbnail(a))) : templates;
  const run = async (fn: () => Promise<unknown>, ok?: string) => {
    try {
      await fn();
      await refreshTemplates();
      if (ok) notify(ok);
    } catch (e) {
      notify(String(e), "error");
    }
  };
  const importOne = async () => {
    const f = await pickFile("Template", ["json"]);
    if (f) await run(() => api.importTemplate(f), "Template imported");
  };
  const exportOne = async (t: Template) => {
    const path = await save({ defaultPath: `${t.name}.json`, filters: [{ name: "Template", extensions: ["json"] }] });
    if (path) await run(() => api.exportTemplate(t.id, path), "Template exported");
  };
  const rename = (t: Template) => {
    const name = window.prompt("Template name", t.name);
    if (name?.trim()) void run(() => api.renameTemplate(t.id, name.trim()));
  };
  return (
    <Modal wide title="Choose a Template" onClose={() => setModal(null)}>
      <div className="mb-5 flex items-start justify-between gap-6">
        <p className="text-ink-400">
          {galleryThumbs
            ? `${withThumbs} of ${templates.length} templates have a thumbnail style so far. ${rows.some((r) => r.image) ? "Shown with your photos." : "Add photos to your questions to see them here."}`
            : "Pick a design to start from. Built-in templates are never overwritten; your edits save as your own copy."}
        </p>
        <div className="w-[220px] shrink-0">
          <Segmented label="Show" value={galleryThumbs ? "thumbnail" : "video"} onChange={(v) => setGalleryThumbs(v === "thumbnail")} options={[{ value: "video", label: "Video" }, { value: "thumbnail", label: "Thumbnail" }]} />
        </div>
      </div>
      <div className={`grid gap-5 ${format === "horizontal" ? "grid-cols-3" : "grid-cols-4"}`}>
        {listed.map((t) => (
          <div key={t.id} className="group">
            <button onClick={() => openTemplate(t)} className={`relative block w-full overflow-hidden rounded-xl bg-ink-900 ring-1 transition-shadow hover:ring-2 hover:ring-line-strong ${sourceId === t.id ? "ring-2 ring-brand-500" : "ring-line"}`} style={{ aspectRatio: ratio }}>
              {galleryThumbs ? <ThumbPreview template={t} /> : <Thumb template={shown.find((x) => x.id === t.id) ?? t} />}
              {t.builtin && <span className="absolute left-2 top-2 rounded-md bg-black/60 px-2 py-0.5 text-[12px] text-white">Built-in</span>}
              {!galleryThumbs && hasThumbnail(t) && (
                <span className="absolute bottom-2 left-2 flex items-center gap-1 rounded-md bg-black/60 px-2 py-0.5 text-[12px] text-white" title="This template can make a matching thumbnail">
                  <ImageIcon size={12} />Thumbnail
                </span>
              )}
            </button>
            <div className="mt-2 flex items-start justify-between gap-1">
              <div className="min-w-0">
                <p className="truncate font-medium">{t.name}</p>
                <p className="truncate text-[12px] text-ink-400">{t.description}</p>
              </div>
              <div className="flex shrink-0 opacity-0 transition-opacity focus-within:opacity-100 group-hover:opacity-100">
                <button title="Duplicate" aria-label={`Duplicate ${t.name}`} className="btn btn-ghost !h-7 !px-2" onClick={() => run(() => api.duplicateTemplate(t.id), "Duplicated")}><Copy size={16} /></button>
                <button title="Export…" aria-label={`Export ${t.name}`} className="btn btn-ghost !h-7 !px-2" onClick={() => exportOne(t)}><Download size={16} /></button>
                {!t.builtin && <button title="Rename" aria-label={`Rename ${t.name}`} className="btn btn-ghost !h-7 !px-2" onClick={() => rename(t)}><Pencil size={16} /></button>}
                {!t.builtin && <button title="Delete" aria-label={`Delete ${t.name}`} className="btn btn-ghost !h-7 !px-2 hover:!text-red-400" onClick={() => window.confirm(`Delete “${t.name}”?`) && run(() => api.deleteTemplate(t.id), "Deleted")}><Trash2 size={16} /></button>}
              </div>
            </div>
          </div>
        ))}
        <button onClick={importOne} className="grid place-items-center rounded-xl ring-1 ring-line text-ink-300 transition-colors hover:bg-ink-800 hover:text-fg" style={{ aspectRatio: ratio }}>
          <span className="flex flex-col items-center gap-2"><FolderInput size={20} />Import Template…</span>
        </button>
      </div>
    </Modal>
  );
}

export function SaveTemplateDialog() {
  const { template, sourceId, templates, setModal, saveAs, saveOver, notify } = useStudio();
  const src = templates.find((t) => t.id === sourceId);
  const [name, setName] = useState(src?.builtin ? `${src.name} (custom)` : `${template?.name ?? "My template"} copy`);
  const canUpdate = src && !src.builtin;
  const wrap = (fn: () => Promise<void>) => fn().catch((e) => notify(String(e), "error"));
  return (
    <Modal title="Save as Template" onClose={() => setModal(null)}>
      <p className="mb-4 text-ink-400">Your design — colors, fonts, layout, timer and sounds — becomes a reusable template you can apply to any word or a whole CSV.</p>
      <input autoFocus className="field mb-5" value={name} onChange={(e) => setName(e.target.value)} onKeyDown={(e) => e.key === "Enter" && wrap(() => saveAs(name))} />
      <div className="flex justify-end gap-3">
        {canUpdate && <button className="btn" onClick={() => wrap(saveOver)}>Update “{src.name}”</button>}
        <button className="btn btn-primary" onClick={() => wrap(() => saveAs(name))}><Plus size={16} />Save as New Template</button>
      </div>
    </Modal>
  );
}
