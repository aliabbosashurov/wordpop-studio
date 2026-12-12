import { ClipboardCopy, Eye, FileImage, RotateCcw, Video } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import * as D from "../lib/design";
import { baseName, IMAGE_EXT } from "../lib/files";
import { api, pickFile } from "../lib/ipc";
import { FORMAT_LIST, FORMATS, formatOf, parseFormat } from "../lib/format";
import { aiPrompt, buildJob, fileNameFor, findTemplate, fitJob, imagePaths, parseSpec, sampleSpec, type ImageFit, type JobSpec } from "../lib/jobSpec";
import { useStudio } from "../store";
import { Field, Segmented, Select, Slider, Toggle } from "./controls";
import { OutputFields } from "./Output";
import { Modal } from "./Templates";


/**
 * "From JSON": paste a description of one or many videos (for example written
 * by an AI assistant) or edit the sample, pick values with the controls on the
 * right, then preview the first video or create all of them.
 */
export function JsonDialog() {
  const { template, rows, templates, setModal, loadJob, notify, output } = useStudio();
  const sample = useMemo(() => sampleSpec(template!, rows), [template, rows]);
  const [text, setText] = useState(() => JSON.stringify(sample, null, 2));
  const [missing, setMissing] = useState<string[]>([]);
  const [busy, setBusy] = useState(false);
  const parsed = useMemo(() => parseSpec(text, templates), [text, templates]);
  const spec = parsed.spec;

  // Warn about image paths that don't exist (an AI may invent paths).
  useEffect(() => {
    if (!spec) return setMissing([]);
    const paths = imagePaths(spec);
    const id = window.setTimeout(() => {
      api.filesExist(paths).then((ok) => setMissing(paths.filter((_, i) => !ok[i]))).catch(() => setMissing([]));
    }, 300);
    return () => window.clearTimeout(id);
  }, [spec]);

  /** Edits the JSON through the pickers: parse, change, write back formatted. */
  const mutate = (fn: (s: JobSpec) => void) => {
    if (!spec) return;
    const next = structuredClone(spec);
    fn(next);
    setText(JSON.stringify(next, null, 2));
  };

  const questions = spec?.videos.reduce((n, v) => n + v.entries.length, 0) ?? 0;
  const resolved = spec?.template ? findTemplate(templates, spec.template) : undefined;

  const preview = async () => {
    if (!spec) return;
    try {
      const job = await fitJob(buildJob(spec, spec.videos[0]!, templates, template!), api.fitTemplates);
      loadJob(job.template, job.rows);
      notify(`Loaded “${spec.videos[0]!.name}” into the editor`);
    } catch (e) {
      notify(String(e), "error");
    }
  };

  const create = async () => {
    if (!spec) return;
    setBusy(true);
    let queued = 0;
    for (const [i, video] of spec.videos.entries()) {
      try {
        const job = await fitJob(buildJob(spec, video, templates, template!), api.fitTemplates);
        await api.exportVideo(job.template, job.rows, fileNameFor(spec, video, i), spec.outputDir?.trim() || output.dir || undefined);
        queued++;
      } catch (e) {
        notify(`“${video.name}”: ${String(e)}`, "error");
      }
    }
    setBusy(false);
    if (queued) {
      notify(`Started ${queued} video${queued > 1 ? "s" : ""} — see the export panel`);
      setModal(null);
    }
  };

  const copyPrompt = async () => {
    try {
      await navigator.clipboard.writeText(aiPrompt(sample));
      notify("Copied. Paste it into your AI chat, then paste its reply here.");
    } catch {
      notify("Could not copy to the clipboard.", "error");
    }
  };

  const FITS: { value: ImageFit; label: string }[] = [{ value: "fill", label: "Fill" }, { value: "fit", label: "Fit" }, { value: "stretch", label: "Stretch" }];

  const chooseImage = async (v: number, e: number) => {
    const f = await pickFile("Images", IMAGE_EXT);
    if (f) mutate((s) => (s.videos[v]!.entries[e]!.image = f));
  };

  return (
    <Modal wide title="Create Videos from JSON" onClose={() => setModal(null)}>
      <p className="mb-4 text-ink-400">
        Paste JSON from your AI assistant or edit the sample. The pickers on the right set the template, language and photos.
      </p>
      <div className="grid grid-cols-[minmax(0,1fr)_300px] gap-5">
        <div className="flex min-w-0 flex-col gap-3">
          <textarea
            spellCheck={false}
            value={text}
            onChange={(e) => setText(e.target.value)}
            className="field h-[400px] resize-none font-mono text-[12px] leading-[1.55]"
            style={{ whiteSpace: "pre", overflow: "auto" }}
          />
          {parsed.errors.length > 0 ? (
            <ul className="space-y-1 rounded-lg bg-ink-850 p-3 text-[12px] ring-1 ring-line">
              {parsed.errors.map((e) => (
                <li key={e} className="flex gap-2"><span className="mt-1.5 h-2 w-2 shrink-0 rounded-full bg-red-400" />{e}</li>
              ))}
            </ul>
          ) : (
            <p className="flex items-center gap-2 rounded-lg bg-ink-850 p-3 text-[12px] ring-1 ring-line">
              <span className="h-2 w-2 shrink-0 rounded-full bg-emerald-400" />
              {spec!.videos.length} video{spec!.videos.length > 1 ? "s" : ""}, {questions} question{questions > 1 ? "s" : ""}, template “{resolved?.name ?? template!.name}”
            </p>
          )}
          {missing.length > 0 && (
            <ul className="space-y-1 rounded-lg bg-ink-850 p-3 text-[12px] ring-1 ring-line">
              {missing.map((m) => (
                <li key={m} className="flex gap-2"><span className="mt-1.5 h-2 w-2 shrink-0 rounded-full bg-amber-400" />Image not found: {m}</li>
              ))}
            </ul>
          )}
          <div className="flex gap-2">
            <button className="btn" onClick={() => setText(JSON.stringify(sample, null, 2))}>
              <RotateCcw size={16} />Reset to Sample
            </button>
            <button className="btn" onClick={copyPrompt}>
              <ClipboardCopy size={16} />Copy Instructions for AI
            </button>
          </div>
        </div>

        <div className="max-h-[480px] space-y-4 overflow-y-auto pr-1">
          {!spec ? (
            <p className="text-[13px] text-ink-400">Fix the JSON on the left to use the pickers.</p>
          ) : (
            <>
              <Field label="Template">
                <Select value={resolved?.name ?? template!.name} options={templates.map((t) => ({ value: t.name, label: t.name }))} onChange={(v) => mutate((s) => (s.template = v))} />
              </Field>
              <Field label="Video shape">
                <Segmented
                  value={parseFormat(spec.format) ?? formatOf(template!)}
                  options={FORMAT_LIST.map((f) => ({ value: f.id, label: `${f.name} (${f.ratio})` }))}
                  onChange={(v) => mutate((s) => (s.format = FORMATS[v].code))}
                />
              </Field>
              <Field label="Language flag">
                <Select
                  value={D.languageCode(spec.flag ?? "us") ?? "us"}
                  options={D.LANGUAGES.map((l) => ({ value: l.code, label: l.name }))}
                  onChange={(v) => mutate((s) => (s.flag = v))}
                />
              </Field>
              <Field label="Countdown">
                <Slider value={spec.countdownSeconds ?? 3} min={1} max={15} unit="s" onChange={(v) => mutate((s) => (s.countdownSeconds = v))} />
              </Field>
              <OutputFields
                dir={spec.outputDir?.trim() || output.dir}
                name={spec.fileName ?? ""}
                onDir={(d) => mutate((s) => (s.outputDir = d))}
                onName={(n) => mutate((s) => (s.fileName = n))}
                namePlaceholder="{name}"
                hint="{name} is the video's name, {n} its number. With several videos a number is added if missing."
              />
              {spec.videos.map((video, vi) => (
                <div key={vi} className="space-y-3 rounded-xl bg-ink-850 p-4 ring-1 ring-line">
                  <p className="truncate text-[12px] text-ink-300">{video.name || `Video ${vi + 1}`}</p>
                  {video.entries.map((entry, ei) => (
                    <div key={ei} className="space-y-2 border-t border-line pt-2 first:border-0 first:pt-0">
                      <p className="truncate text-[13px] font-medium">{entry.word}</p>
                      <button className="btn w-full justify-start truncate" onClick={() => chooseImage(vi, ei)}>
                        <FileImage size={16} />
                        <span className="truncate">{baseName(entry.image) ?? "Choose Image…"}</span>
                      </button>
                      <Toggle label="Remove background" checked={!!entry.removeBackground} onChange={(on) => mutate((s) => (s.videos[vi]!.entries[ei]!.removeBackground = on))} />
                      <Segmented value={entry.fit ?? "fill"} options={FITS} onChange={(v) => mutate((s) => (s.videos[vi]!.entries[ei]!.fit = v))} />
                    </div>
                  ))}
                </div>
              ))}
            </>
          )}
        </div>
      </div>
      <div className="mt-5 flex justify-end gap-3">
        <button className="btn" disabled={!spec} onClick={preview}>
          <Eye size={16} />Preview First Video
        </button>
        <button className="btn btn-primary" disabled={!spec || busy} onClick={create}>
          <Video size={16} />{busy ? "Starting…" : `Create ${spec?.videos.length ?? 0} Video${(spec?.videos.length ?? 0) === 1 ? "" : "s"}`}
        </button>
      </div>
    </Modal>
  );
}
