import { AlertOctagon, AlertTriangle, CheckCircle2, Loader2 } from "lucide-react";
import { useEffect, useState } from "react";
import type { CheckIssue } from "../types/generated/CheckIssue";

/**
 * Runs a check whenever `deps` change (after a short pause, so typing does not start one per key) and keeps the last
 * answer until the next arrives. `blocked` is true while an error stands in the way of exporting.
 */
export function useChecks(run: () => Promise<CheckIssue[]>, deps: unknown[], enabled = true) {
  const [state, setState] = useState<{ issues: CheckIssue[]; checking: boolean; failed: string | null }>({ issues: [], checking: enabled, failed: null });
  useEffect(() => {
    if (!enabled) return setState({ issues: [], checking: false, failed: null });
    let live = true;
    setState((s) => ({ ...s, checking: true }));
    const timer = setTimeout(() => {
      run()
        .then((issues) => live && setState({ issues, checking: false, failed: null }))
        .catch((e) => live && setState({ issues: [], checking: false, failed: String(e) }));
    }, 250);
    return () => {
      live = false;
      clearTimeout(timer);
    };
    // The caller lists what the check depends on.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [enabled, ...deps]);
  return { ...state, blocked: state.issues.some((i) => i.level === "error") };
}

/** The result of a check: what to fix, or a note that all is well. */
export function Checklist({ issues, checking, failed, heading = "Before you export" }: { issues: CheckIssue[]; checking: boolean; failed?: string | null; heading?: string }) {
  return (
    <section aria-label={heading} aria-live="polite" className="rounded-xl bg-ink-850 p-3 ring-1 ring-line">
      <p className="mb-2 flex items-center gap-2 text-[12px] font-medium text-ink-300">
        {heading}
        {checking && <Loader2 size={12} className="animate-spin" aria-label="Checking" />}
      </p>
      {failed ? (
        <p className="text-[12px] text-ink-400">The check could not run: {failed}</p>
      ) : issues.length === 0 ? (
        <p className="flex items-center gap-2 text-[13px]"><CheckCircle2 size={16} className="shrink-0 text-emerald-400" />{checking ? "Checking…" : "Nothing to fix."}</p>
      ) : (
        <ul className="max-h-[170px] space-y-2 overflow-y-auto">
          {issues.map((i, n) => (
            <li key={n} className="flex items-start gap-2 text-[13px]">
              {i.level === "error" ? <AlertOctagon size={16} className="mt-px shrink-0 text-red-400" aria-label="Error" /> : <AlertTriangle size={16} className="mt-px shrink-0 text-amber-300" aria-label="Warning" />}
              <span>{i.message}</span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
