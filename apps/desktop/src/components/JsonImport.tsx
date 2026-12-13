import { ClipboardCopy, Eye, FileImage, RotateCcw, Video } from "lucide-react";
import { useMemo, useState } from "react";
import * as D from "../lib/design";
import { baseName, IMAGE_EXT } from "../lib/files";
import { api, pickFile } from "../lib/ipc";
import type { CheckIssue } from "../types/generated/CheckIssue";
import { FORMAT_LIST, FORMATS, formatOf, parseFormat } from "../lib/format";
import { aiPrompt, buildJob, fileNameFor, findTemplate, fitJob, parseSpec, sampleSpec, type ImageFit, type JobSpec } from "../lib/jobSpec";
import { useStudio } from "../store";
import { Field, Segmented, Select, Slider, Toggle } from "./controls";
import { Checklist, useChecks } from "./Checks";
import { OutputFields } from "./Output";
import { Modal } from "./Templates";


const SOUND_PICKERS = [
  { field: "music", label: "Background music", kind: "music" },
  { field: "tickSound", label: "Countdown tick", kind: "sound" },
  { field: "timeUpSound", label: "Time's up", kind: "sound" },
  { field: "revealSound", label: "Answer reveal", kind: "sound" },
  { field: "closingSound", label: "Closing screen sound", kind: "sound" },
] as const;

/** Chooses sounds by name. Empty keeps the template's own sound; "none" is silence. */
function SoundFields({ spec, onChange }: { spec: JobSpec; onChange: (field: (typeof SOUND_PICKERS)[number]["field"], value: string) => void }) {
  const assets = useStudio((s) => s.assets);
  const ok = assets.filter((a) => a.status.type === "ok");
  return (
    <>
      {SOUND_PICKERS.map(({ field, label, kind }) => {
        const list = ok.filter((a) => a.kind === kind);
        const groups = [...new Set(list.map((a) => a.category))].map((c) => ({ c, items: list.filter((a) => a.category === c) }));
        const value = spec[field] ?? "";
        const known = value === "" || value === "none" || list.some((a) => a.fileName === value);
        return (
          <Field key={field} label={label}>
            <select className="field appearance-none" value={value} onChange={(e) => onChange(field, e.target.value)}>
              <option value="">Template's own</option>
              <option value="none">None</option>
              {!known && <option value={value}>{value}</option>}
              {groups.map((g) => (
                <optgroup key={g.c} label={(g.c || "other").replace(/-/g, " ")}>
                  {g.items.map((a) => <option key={a.id} value={a.fileName}>{a.fileName}</option>)}
                </optgroup>
              ))}
            </select>
          </Field>
        );
      })}
    </>
  );
}

/**
 * "From JSON": paste a description of one or many videos (for example written
 * by an AI assistant) or edit the sample, pick values with the controls on the
 * right, then preview the first video or create all of them.
 */
export function JsonDialog() {
  const { template, rows, templates, setModal, loadJob, notify, output, assets } = useStudio();
  const sample = useMemo(() => sampleSpec(template!, rows), [template, rows]);
  const [text, setText] = useState(() => JSON.stringify(sample, null, 2));
  const [busy, setBusy] = useState(false);
  const parsed = useMemo(() => parseSpec(text, templates, assets), [text, templates, assets]);
  const spec = parsed.spec;

  // Checks every video the way its own export dialog would: photos, long titles, the save folder. Several videos: each problem says which.
  const checks = useChecks(
    async () => {
      const found: CheckIssue[] = [];
      for (const [i, video] of spec!.videos.slice(0, 30).entries()) {
        const job = await fitJob(buildJob(spec!, video, templates, template!, assets), api.fitTemplates);
        const issues = await api.checkExport(job.template, job.rows, undefined, spec!.outputDir?.trim() || output.dir || undefined);
        for (const issue of issues) {
          if (issue.general) {
            if (!found.some((f) => f.message === issue.message)) found.push(issue);
          } else {
            found.push({ ...issue, message: spec!.videos.length > 1 ? `“${video.name || `Video ${i + 1}`}”: ${issue.message}` : issue.message });
          }
        }
      }
      return found.sort((a, b) => Number(a.level === "warning") - Number(b.level === "warning"));
    },
    [spec, templates, template, assets, output.dir],
    !!spec,
  );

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
      const job = await fitJob(buildJob(spec, spec.videos[0]!, templates, template!, assets), api.fitTemplates);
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
        const job = await fitJob(buildJob(spec, video, templates, template!, assets), api.fitTemplates);
        await api.exportVideo(job.template, job.rows, fileNameFor(spec, video, i, output.name), spec.outputDir?.trim() || output.dir || undefined);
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
      await navigator.clipboard.writeText(aiPrompt(sample, assets));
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
    <Modal large title="Create Videos from JSON" onClose={() => setModal(null)}>
      <p className="mb-4 text-ink-400">
        Paste JSON from your AI assistant or edit the sample. The pickers on the right set the template, language and photos.
      </p>
      <div className="grid grid-cols-[minmax(0,1fr)_300px] gap-5">
        <div className="flex min-w-0 flex-col gap-3">
          <textarea
            spellCheck={false}
            value={text}
            onChange={(e) => setText(e.target.value)}
            className="field h-[min(52vh,520px)] resize-none font-mono text-[12px] leading-[1.55]"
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
          {spec && <Checklist issues={checks.issues} checking={checks.checking} failed={checks.failed} />}
          <div className="flex gap-2">
            <button className="btn" onClick={() => setText(JSON.stringify(sample, null, 2))}>
              <RotateCcw size={16} />Reset to Sample
            </button>
            <button className="btn" onClick={copyPrompt}>
              <ClipboardCopy size={16} />Copy Instructions for AI
            </button>
          </div>
        </div>

        <div className="max-h-[min(62vh,620px)] space-y-4 overflow-y-auto pr-1">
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
              <SoundFields spec={spec} onChange={(field, v) => mutate((s) => { if (v) s[field] = v; else delete s[field]; })} />
              <OutputFields
                dir={spec.outputDir?.trim() || output.dir}
                name={spec.fileName ?? ""}
                onDir={(d) => mutate((s) => (s.outputDir = d))}
                onName={(n) => mutate((s) => (s.fileName = n))}
                namePlaceholder="Automatic: video-001, video-002…"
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
        <button className="btn btn-primary" disabled={!spec || busy || checks.blocked} title={checks.blocked ? "Fix the errors in the checks first" : undefined} onClick={create}>
          <Video size={16} />{busy ? "Starting…" : `Create ${spec?.videos.length ?? 0} Video${(spec?.videos.length ?? 0) === 1 ? "" : "s"}`}
        </button>
      </div>
    </Modal>
  );
}
