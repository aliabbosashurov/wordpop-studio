import { CheckCircle2, FolderOpen, Loader2, X, XCircle } from "lucide-react";
import { api } from "../lib/ipc";
import { useStudio } from "../store";

export function Toasts() {
  const { toasts, dismiss } = useStudio();
  return (
    <div role="region" aria-label="Notifications" aria-live="polite" className="pointer-events-none fixed bottom-5 left-1/2 z-50 flex -translate-x-1/2 flex-col items-center gap-2">
      {toasts.map((t) => (
        <button key={t.id} role={t.tone === "error" ? "alert" : "status"} title="Click to dismiss" onClick={() => dismiss(t.id)} className={`rise pointer-events-auto max-w-[520px] rounded-xl px-4 py-3 text-[13px] text-left shadow-float ring-1 ${t.tone === "error" ? "bg-red-950 text-red-100 ring-red-800" : "bg-ink-800 text-fg ring-line-strong"}`}>
          {t.text}
        </button>
      ))}
    </div>
  );
}

export function ExportTray() {
  const jobs = useStudio((s) => s.jobs);
  if (!jobs.length) return null;
  const active = jobs.some((j) => j.state.type === "queued" || j.state.type === "running");
  return (
    <div className="rise fixed bottom-5 right-5 z-30 w-[340px] overflow-hidden rounded-2xl bg-ink-850 shadow-float ring-1 ring-line">
      <div className="flex items-center justify-between border-b border-line px-4 py-3">
        <span className="font-medium">Exports</span>
        {!active && <button className="text-[12px] text-ink-400 hover:text-fg" onClick={() => api.clearJobs().then(() => useStudio.setState({ jobs: [] }))}>Clear</button>}
      </div>
      <ul className="max-h-[260px] divide-y divide-line overflow-auto">
        {jobs.map((j) => {
          const s = j.state;
          const pct = s.type === "running" && s.progress.framesTotal ? Math.round((s.progress.framesDone / s.progress.framesTotal) * 100) : 0;
          return (
            <li key={j.id} className="px-4 py-3">
              <div className="flex items-center gap-3">
                {s.type === "done" ? <CheckCircle2 size={16} className="text-emerald-400" /> : s.type === "failed" || s.type === "cancelled" ? <XCircle size={16} className="text-red-400" /> : <Loader2 size={16} className="animate-spin text-ink-300" />}
                <div className="min-w-0 flex-1">
                  <p className="truncate font-medium">{j.projectName}</p>
                  <p className="text-[12px] tabular-nums text-ink-400">
                    {s.type === "queued" && "Waiting…"}
                    {s.type === "running" && `${s.progress.stage === "rendering" ? `Rendering ${pct}%` : s.progress.stage}${s.progress.etaSeconds ? ` · ${Math.ceil(s.progress.etaSeconds)}s left` : ""}`}
                    {s.type === "done" && `Done · ${(s.outcome.durationMs / 1000).toFixed(1)}s video`}
                    {s.type === "failed" && s.error.split("\n")[0]}
                    {s.type === "cancelled" && "Cancelled"}
                  </p>
                </div>
                {s.type === "done" && <button className="btn btn-ghost !h-7 !px-2" title="Show in Finder" aria-label={`Show ${j.projectName} in Finder`} onClick={() => api.reveal(s.outcome.outputPath)}><FolderOpen size={16} /></button>}
                {(s.type === "queued" || s.type === "running") && <button className="btn btn-ghost !h-7 !px-2" title="Cancel" aria-label={`Cancel ${j.projectName}`} onClick={() => api.cancelJob(j.id)}><X size={16} /></button>}
              </div>
              {s.type === "running" && <div role="progressbar" aria-label={`Exporting ${j.projectName}`} aria-valuemin={0} aria-valuemax={100} aria-valuenow={pct} className="mt-2 h-1 overflow-hidden rounded bg-ink-700"><div className="h-full origin-left bg-brand-500 transition-transform" style={{ transform: `scaleX(${pct / 100})` }} /></div>}
            </li>
          );
        })}
      </ul>
    </div>
  );
}
