import { AlertTriangle, CheckCircle2, FileSpreadsheet, FolderOpen } from "lucide-react";
import { useState } from "react";
import { api, pickFile, pickFolder, type Row } from "../lib/ipc";
import { useStudio } from "../store";
import type { ImageMatch } from "../types/generated/ImageMatch";
import { Checklist, useChecks } from "./Checks";
import { OutputFields } from "./Output";
import { Modal } from "./Templates";

export function BatchDialog() {
  const { template, setModal, notify, output, setOutput } = useStudio();
  const [rows, setRows] = useState<Row[]>([]);
  const [file, setFile] = useState<string>();
  const [warnings, setWarnings] = useState<string[]>([]);
  const [folder, setFolder] = useState<string>();
  const [matches, setMatches] = useState<ImageMatch[]>([]);
  const [busy, setBusy] = useState(false);

  const catchErr = (e: unknown) => notify(String(e), "error");
  const chooseCsv = async () => {
    const f = await pickFile("CSV", ["csv", "tsv", "txt"]);
    if (!f) return;
    try {
      const r = await api.parseCsv(f);
      setRows(r.rows);
      setWarnings(r.warnings);
      setFile(f);
      if (folder) setMatches(await api.matchImages(r.rows, folder));
    } catch (e) {
      catchErr(e);
    }
  };
  const chooseFolder = async () => {
    const f = await pickFolder();
    if (!f) return;
    setFolder(f);
    if (rows.length) setMatches(await api.matchImages(rows, f).catch((e) => (catchErr(e), [])));
  };
  const run = async () => {
    if (!template) return;
    setBusy(true);
    try {
      const jobs = await api.exportBatch(template, rows, folder, output.name.trim() || undefined, output.dir || undefined);
      notify(`Queued ${jobs.length} video${jobs.length === 1 ? "" : "s"}`);
      setModal(null);
    } catch (e) {
      catchErr(e);
    } finally {
      setBusy(false);
    }
  };
  const checks = useChecks(() => api.checkExport(template!, rows, folder, output.dir || undefined), [template, rows, folder, output.dir], rows.length > 0);
  const missing = matches.filter((m) => !m.matched).length;

  return (
    <Modal large title="Create Videos from a Spreadsheet" onClose={() => setModal(null)}>
      <p className="mb-5 text-ink-400">
        Apply <b className="text-fg">{template?.name}</b> to every row. Columns: <code>word</code>, <code>pronunciation</code>, <code>definition</code>, <code>image</code> (file name).
      </p>
      <div className="mb-5 grid grid-cols-2 gap-3">
        <button className="btn !h-12 justify-start" onClick={chooseCsv}><FileSpreadsheet size={16} /><span className="truncate">{file ? file.split("/").pop() : "Choose CSV File…"}</span></button>
        <button className="btn !h-12 justify-start" onClick={chooseFolder}><FolderOpen size={16} /><span className="truncate">{folder ? folder.split("/").pop() : "Images Folder (Optional)…"}</span></button>
      </div>
      {warnings.map((w) => (
        <p key={w} className="mb-2 flex items-center gap-2 text-amber-300"><AlertTriangle size={16} />{w}</p>
      ))}
      {rows.length > 0 && (
        <div className="max-h-[min(40vh,420px)] overflow-auto rounded-xl ring-1 ring-line">
          <table className="w-full text-left text-[13px]">
            <thead className="sticky top-0 bg-ink-800 text-ink-300">
              <tr><th className="px-3 py-2">#</th><th className="px-3 py-2">Word</th><th className="px-3 py-2">Pronunciation</th><th className="px-3 py-2">Definition</th><th className="px-3 py-2">Image</th></tr>
            </thead>
            <tbody>
              {rows.map((r, i) => {
                const m = matches.find((x) => x.row === i);
                return (
                  <tr key={i} className="border-t border-line">
                    <td className="px-3 py-2 text-ink-400">{i + 1}</td>
                    <td className="px-3 py-2 font-medium">{r.word}</td>
                    <td className="px-3 py-2 text-ink-300">{r.pronunciation}</td>
                    <td className="max-w-[240px] truncate px-3 py-2 text-ink-300">{r.definition}</td>
                    <td className="px-3 py-2">{m ? (m.matched ? <CheckCircle2 size={16} className="text-emerald-400" /> : <AlertTriangle size={16} className="text-amber-300" />) : <span className="text-ink-400">{r.image}</span>}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
      <div className="mt-5">
        <OutputFields dir={output.dir} name={output.name} onDir={(dir) => void setOutput({ dir })} onName={(name) => void setOutput({ name })} namePlaceholder="Automatic: video-001, video-002…" hint="Use {n} for the row number, e.g. “Quiz {n}”. Without {n} or {project}, the number is added for you." />
      </div>
      {rows.length > 0 && <div className="mt-5"><Checklist issues={checks.issues} checking={checks.checking} failed={checks.failed} /></div>}
      <div className="mt-6 flex items-center justify-between">
        <span className="text-ink-400">{rows.length ? `${rows.length} video${rows.length === 1 ? "" : "s"}${missing ? ` · ${missing} without an image` : ""}` : "No file chosen yet"}</span>
        <button className="btn btn-primary !h-10" disabled={!rows.length || busy || checks.blocked} title={checks.blocked ? "Fix the errors above first" : undefined} onClick={run}>Export {rows.length || ""} {rows.length === 1 ? "Video" : "Videos"}</button>
      </div>
    </Modal>
  );
}
