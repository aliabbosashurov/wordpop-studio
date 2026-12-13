import { Download, FolderOpen } from "lucide-react";
import { useState } from "react";
import { api, pickFolder } from "../lib/ipc";
import { useStudio } from "../store";
import { Field, Text } from "./controls";
import { Checklist, useChecks } from "./Checks";
import { Modal } from "./Templates";

/** Folder and file name pickers, shared by the export, JSON and CSV dialogs. */
export function OutputFields({ dir, name, onDir, onName, namePlaceholder, hint }: { dir: string; name: string; onDir: (d: string) => void; onName: (n: string) => void; namePlaceholder: string; hint?: string; }) {
  const choose = async () => {
    const f = await pickFolder();
    if (f) onDir(f);
  };
  return (
    <div className="space-y-4">
      <Field label="Save to folder">
        <div className="flex items-center gap-2">
          <button className="btn min-w-0 flex-1 justify-start" onClick={choose} title={dir}>
            <FolderOpen size={16} />
            <span className="truncate">{dir ? dir.split("/").filter(Boolean).slice(-2).join(" / ") : "Choose Folder…"}</span>
          </button>
        </div>
      </Field>
      <Field label="File name" hint={hint ?? "Without .mp4. Left empty, videos are numbered video-001, video-002… An existing file is never overwritten."}>
        <Text value={name} placeholder={namePlaceholder} onChange={onName} />
      </Field>
    </div>
  );
}

/** "Export Video": where to save it and what to call it. */
export function ExportDialog() {
  const { template, rows, output, setOutput, setModal, notify } = useStudio();
  const [busy, setBusy] = useState(false);
  const checks = useChecks(() => api.checkExport(template!, rows, undefined, output.dir || undefined), [template, rows, output.dir]);
  const run = async () => {
    if (!template) return;
    setBusy(true);
    try {
      await api.exportVideo(template, rows, output.name.trim() || undefined, output.dir || undefined);
      notify("Export started");
      setModal(null);
    } catch (e) {
      notify(String(e), "error");
    } finally {
      setBusy(false);
    }
  };
  return (
    <Modal title="Export Video" onClose={() => setModal(null)}>
      <OutputFields dir={output.dir} name={output.name} onDir={(dir) => void setOutput({ dir })} onName={(name) => void setOutput({ name })} namePlaceholder="Automatic: video-001, video-002…" />
      <div className="mt-5"><Checklist issues={checks.issues} checking={checks.checking} failed={checks.failed} /></div>
      <div className="mt-6 flex justify-end">
        <button className="btn btn-primary" disabled={busy || checks.blocked} title={checks.blocked ? "Fix the errors above first" : undefined} onClick={run}>
          <Download size={16} />{busy ? "Starting…" : "Export"}
        </button>
      </div>
    </Modal>
  );
}
