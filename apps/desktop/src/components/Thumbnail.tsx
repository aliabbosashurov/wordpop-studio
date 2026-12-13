import { FolderSearch, ImageIcon, Layers, RotateCcw, Ruler } from "lucide-react";
import { useEffect, useState } from "react";
import { FORMATS } from "../lib/format";
import { api, exportThumbnail, type Row } from "../lib/ipc";
import { hasThumbnail, THUMBNAIL_SIZES, titleWords } from "../lib/thumbnail";
import { useStudio } from "../store";
import type { ThumbnailArgs } from "../lib/ipc";
import type { Template } from "../types/generated/Template";
import type { ThumbnailDesign } from "../types/generated/ThumbnailDesign";
import type { ThumbnailGuide } from "../types/generated/ThumbnailGuide";
import { Checklist, useChecks } from "./Checks";
import { Field, Select, Toggle } from "./controls";
import { OutputFields } from "./Output";
import { Suggestions } from "./Suggestions";
import { Modal } from "./Templates";
import { FrameCanvas, useThumbnailArgs, useThumbnailFrame } from "./ThumbnailCanvas";

const questionLabel = (r: Row, i: number) => `${i + 1}. ${r.word?.trim() || "Untitled"}`;

/** "Create Thumbnail": the live thumbnail of the chosen template, its text and photos, and where to save it. */
export function ThumbnailDialog() {
  const { template, setModal, setGalleryThumbs } = useStudio();
  const args = useThumbnailArgs(template);
  const design = template && hasThumbnail(template) ? template.thumbnail : null;
  if (!template || !design || !args) {
    return (
      <Modal title="Create Thumbnail" onClose={() => setModal(null)}>
        <div className="flex flex-col items-center gap-4 py-6 text-center">
          <ImageIcon size={28} className="text-ink-400" />
          <div>
            <p className="font-medium">“{template?.name}” has no thumbnail style yet</p>
            <p className="mt-1 text-ink-400">Thumbnail styles are being added one template at a time. Pick one that has it.</p>
          </div>
          <button className="btn btn-primary" onClick={() => (setGalleryThumbs(true), setModal("templates"))}>
            <Layers size={16} />Browse Templates with Thumbnails
          </button>
        </div>
      </Modal>
    );
  }
  return <ThumbnailEditor template={template} args={args} design={design} />;
}

/** The areas an app covers or crops, drawn over the preview. */
function GuideOverlay({ guides }: { guides: ThumbnailGuide[] }) {
  return (
    <div className="pointer-events-none absolute inset-0" aria-hidden>
      {guides.map((g, i) => (
        <div
          key={i}
          className={`absolute flex items-end justify-center overflow-hidden text-[10px] font-medium leading-tight text-white ${g.cropped ? "bg-black/60" : "border border-dashed border-white/80 bg-red-500/45"}`}
          style={{ left: `${g.x * 100}%`, top: `${g.y * 100}%`, width: `${g.width * 100}%`, height: `${g.height * 100}%` }}
        >
          <span className="px-1 pb-0.5 text-center">{g.label}</span>
        </div>
      ))}
    </div>
  );
}

/** The same thumbnail at the sizes a viewer meets it at, which is where weak ones fail. */
function FeedSizes({ frame, vertical }: { frame: ReturnType<typeof useThumbnailFrame>["frame"]; vertical: boolean }) {
  const sizes = vertical
    ? [{ label: "Reels feed", width: 150 }, { label: "Small", width: 90 }]
    : [{ label: "Phone feed", width: 360 }, { label: "Suggested", width: 168 }, { label: "Small", width: 110 }];
  return (
    <div>
      <p className="mb-2 text-[12px] text-ink-300">How it looks in a feed</p>
      <div className="flex flex-wrap items-end gap-4">
        {sizes.map((s) => (
          <figure key={s.label} className="space-y-1">
            <FrameCanvas frame={frame} cssWidth={s.width} className="block rounded-md ring-1 ring-line" />
            <figcaption className="text-[11px] text-ink-400">{s.label} · {s.width}px</figcaption>
          </figure>
        ))}
        {vertical && (
          <figure className="space-y-1">
            <div className="overflow-hidden rounded-md ring-1 ring-line" style={{ width: 120, aspectRatio: "3 / 4" }}>
              <FrameCanvas frame={frame} cssWidth={120} className="block -translate-y-[12.5%]" />
            </div>
            <figcaption className="text-[11px] text-ink-400">Profile grid · 3:4</figcaption>
          </figure>
        )}
      </div>
    </div>
  );
}

function ThumbnailEditor({ template, args, design }: { template: Template; args: ThumbnailArgs; design: ThumbnailDesign }) {
  const { rows, format, thumb, setThumb, setModal, output, setOutput, notify } = useStudio();
  const [name, setName] = useState("");
  const [busy, setBusy] = useState(false);
  const [saved, setSaved] = useState<string | null>(null);
  const [showGuides, setShowGuides] = useState(true);
  const [guides, setGuides] = useState<ThumbnailGuide[]>([]);
  const [follows, setFollows] = useState<string[]>([]);
  const vertical = format === "vertical";
  const size = THUMBNAIL_SIZES[vertical ? "vertical" : "horizontal"];
  const { frame, error } = useThumbnailFrame(args, 0.5, true);
  const checks = useChecks(
    async () => {
      const r = await api.checkThumbnail(args);
      setGuides(r.guides);
      return r.issues;
    },
    [args],
  );
  useEffect(() => {
    let live = true;
    api.thumbnailFollows(template).then((l) => live && setFollows(l)).catch(() => live && setFollows([]));
    return () => {
      live = false;
    };
  }, [template]);

  const words = titleWords(args.title);
  const toggleWord = (i: number) => setThumb({ highlight: args.highlight.includes(i) ? args.highlight.filter((x) => x !== i) : [...args.highlight, i].sort((a, b) => a - b) });
  const withPhoto = rows.flatMap((r, i) => (r.image ? [i] : []));
  const slots = Array.from({ length: design.frames }, (_, n) => n);
  const setSlot = (slot: number, row: number) => {
    const next = slots.map((k) => args.picks[k] ?? args.picks[args.picks.length - 1] ?? row);
    next[slot] = row;
    setThumb({ picks: next });
  };
  const run = async () => {
    setBusy(true);
    try {
      const path = await exportThumbnail(args, name.trim() || undefined, output.dir || undefined);
      setSaved(path);
      notify(`Saved thumbnail “${path.split("/").pop()}”`);
    } catch (e) {
      notify(String(e), "error");
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal large title="Create Thumbnail" onClose={() => setModal(null)}>
      <div className="flex gap-6">
        <div className="min-w-0 flex-1 space-y-4">
          <div className="grid place-items-center rounded-xl bg-ink-900 p-4 ring-1 ring-line">
            <div className={`relative ${vertical ? "inline-block" : "w-full"}`}>
              <FrameCanvas frame={frame} className={`block rounded-md shadow-float ring-1 ring-line ${vertical ? "h-[52vh] w-auto" : "h-auto w-full"}`} />
              {showGuides && <GuideOverlay guides={guides} />}
              {error && <span className="sr-only" role="alert">{error}</span>}
            </div>
          </div>
          <div className="flex items-center justify-between">
            <button className="btn btn-ghost" aria-pressed={showGuides} onClick={() => setShowGuides(!showGuides)} title="Shows where YouTube or Instagram cover or crop the picture">
              <Ruler size={16} />{showGuides ? "Hide" : "Show"} app overlays
            </button>
          </div>
          <FeedSizes frame={frame} vertical={vertical} />
          <Checklist heading="Checks" issues={checks.issues} checking={checks.checking} failed={checks.failed} />
        </div>
        <div className="w-[320px] shrink-0 space-y-5">
          <div>
            <p className="font-medium">{template.name}</p>
            <p className="text-[12px] text-ink-400">
              {FORMATS[format ?? "horizontal"].name} video · {size.width} × {size.height} · {size.use}
            </p>
          </div>
          <Field label="Title">
            <textarea className="field resize-none" rows={3} value={args.title} placeholder="Type or paste a title" onChange={(e) => setThumb({ title: e.target.value })} />
          </Field>
          <Suggestions kind="thumbnailTitles" onPick={(title) => setThumb({ title, highlight: null })} />
          <div className="space-y-2">
            <p className="text-[12px] text-ink-300">Highlight</p>
            {words.length === 0 ? (
              <p className="text-[12px] text-ink-400">Type a title, then click the words that should stand out.</p>
            ) : (
              <div className="flex flex-wrap gap-1.5">
                {words.map((w, i) => (
                  <button key={i} aria-pressed={args.highlight.includes(i)} onClick={() => toggleWord(i)} className={`rounded-md px-2 py-1 text-[12px] font-medium ring-1 transition-colors ${args.highlight.includes(i) ? "bg-red-500 text-white ring-red-500" : "text-ink-300 ring-line hover:text-fg"}`}>
                    {w}
                  </button>
                ))}
              </div>
            )}
          </div>
          <div className="space-y-3">
            <p className="text-[12px] text-ink-300">Photos</p>
            {withPhoto.length === 0 ? (
              <p className="text-[12px] text-ink-400">Add a photo to a question and it appears here.</p>
            ) : (
              slots.map((n) => (
                <Select
                  key={n}
                  value={args.picks[n] ?? args.picks[args.picks.length - 1] ?? withPhoto[0]!}
                  options={withPhoto.map((i) => ({ value: i, label: `Photo ${n + 1}: ${questionLabel(rows[i]!, i)}` }))}
                  onChange={(i) => setSlot(n, i)}
                />
              ))
            )}
          </div>
          {follows.length > 0 && (
            <div className="space-y-1">
              <Toggle label="Match my video's look" checked={thumb.follow} onChange={(follow) => setThumb({ follow })} />
              <p className="text-[12px] text-ink-400">{thumb.follow ? `Uses what you changed on the video: ${follows.join(", ").toLowerCase()}.` : `Uses the template's own look. Your changes (${follows.join(", ").toLowerCase()}) are left out.`}</p>
            </div>
          )}
          <button className="btn btn-ghost !px-2 text-ink-300" onClick={() => setThumb({ title: null, highlight: null, picks: null })}>
            <RotateCcw size={16} />Reset
          </button>
          <OutputFields
            dir={output.dir}
            name={name}
            onDir={(dir) => void setOutput({ dir })}
            onName={setName}
            namePlaceholder="Automatic: thumbnail-001, thumbnail-002…"
            hint="Without .jpg. Left empty, thumbnails are numbered thumbnail-001, thumbnail-002… An existing file is never overwritten."
          />
          <div className="flex items-center justify-end gap-3">
            {saved && (
              <button className="btn btn-ghost" onClick={() => void api.reveal(saved)} title="Show in Finder">
                <FolderSearch size={16} />Show
              </button>
            )}
            <button className="btn btn-primary" disabled={busy} onClick={run}>
              <ImageIcon size={16} />{busy ? "Saving…" : "Save Thumbnail"}
            </button>
          </div>
        </div>
      </div>
    </Modal>
  );
}
