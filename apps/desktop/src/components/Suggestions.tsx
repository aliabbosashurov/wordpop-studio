import { Lightbulb, Settings, Shuffle } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import type { ListKind } from "../lib/suggestions";
import { useStudio } from "../store";

/** The lamp: the user's saved sentences to pick from, a shuffle for a random one, and a link to where the list is kept. */
export function Suggestions({ kind, onPick }: { kind: ListKind; onPick: (sentence: string) => void }) {
  const items = useStudio((s) => s.suggestions[kind]);
  const openSettings = useStudio((s) => s.openSettings);
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return;
    const down = (e: MouseEvent) => !box.current?.contains(e.target as Node) && setOpen(false);
    window.addEventListener("mousedown", down);
    return () => window.removeEventListener("mousedown", down);
  }, [open]);
  return (
    <div ref={box} className="relative flex gap-1">
      <button className="btn" aria-haspopup="listbox" aria-expanded={open} onClick={() => setOpen(!open)}>
        <Lightbulb size={16} />Suggestions
      </button>
      <button className="btn btn-ghost !px-2" title="Pick a random suggestion" aria-label="Pick a random suggestion" disabled={items.length === 0} onClick={() => onPick(items[Math.floor(Math.random() * items.length)]!)}>
        <Shuffle size={16} />
      </button>
      {open && (
        <div role="listbox" className="rise absolute left-0 top-full z-30 mt-2 w-[340px] rounded-xl bg-ink-850 p-1 shadow-float ring-1 ring-line">
          <div className="max-h-[260px] overflow-y-auto">
            {items.length === 0 && <p className="px-3 py-2 text-[12px] text-ink-400">No suggestions yet. Add some in Settings.</p>}
            {items.map((t, i) => (
              <button key={i} role="option" aria-selected={false} className="block w-full rounded-md px-3 py-2 text-left text-[13px] transition-colors hover:bg-ink-800" onClick={() => (onPick(t), setOpen(false))}>
                {t}
              </button>
            ))}
          </div>
          <button className="flex h-8 w-full items-center gap-2 border-t border-line px-3 text-left text-[12px] text-ink-300 transition-colors hover:text-fg" onClick={() => openSettings(kind)}>
            <Settings size={14} />Edit the list in Settings…
          </button>
        </div>
      )}
    </div>
  );
}
