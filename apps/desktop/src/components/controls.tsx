import { ChevronDown, Image as ImageIcon, X } from "lucide-react";
import { useState, type ReactNode } from "react";
import { rgb, withAlphaOf } from "../lib/design";

export function Section({ icon, title, summary, defaultOpen = false, children }: { icon: ReactNode; title: string; summary?: string; defaultOpen?: boolean; children: ReactNode }) {
  const [open, setOpen] = useState(defaultOpen);
  return (
    <section className="border-b border-line">
      <button onClick={() => setOpen(!open)} className="flex w-full items-center gap-3 px-4 py-3 text-left transition-colors hover:bg-ink-850" aria-expanded={open}>
        <span className="grid h-4 w-4 shrink-0 place-items-center text-ink-400">{icon}</span>
        <span className="min-w-0 flex-1">
          <span className="block text-[14px] font-medium">{title}</span>
          {summary && !open && <span className="block max-w-[260px] truncate text-[12px] text-ink-400">{summary}</span>}
        </span>
        <ChevronDown size={16} strokeWidth={1.5} className={`shrink-0 text-ink-400 transition-transform ${open ? "rotate-180" : ""}`} />
      </button>
      {open && <div className="rise space-y-4 px-4 pb-6 pt-2">{children}</div>}
    </section>
  );
}

export function Field({ label, hint, children, inline }: { label: string; hint?: string; children: ReactNode; inline?: boolean }) {
  return (
    <label className={inline ? "flex items-center justify-between gap-3" : "block space-y-2"}>
      <span className="block text-[12px] text-ink-300">{label}</span>
      {children}
      {hint && <span className="block text-[12px] text-ink-400">{hint}</span>}
    </label>
  );
}

export function Text({ value, onChange, placeholder, multiline }: { value: string; onChange: (v: string) => void; placeholder?: string; multiline?: boolean }) {
  return multiline ? (
    <textarea className="field resize-none" rows={3} value={value} placeholder={placeholder} onChange={(e) => onChange(e.target.value)} />
  ) : (
    <input className="field" value={value} placeholder={placeholder} onChange={(e) => onChange(e.target.value)} />
  );
}

export function Select<T extends string | number>({ value, options, onChange }: { value: T; options: { value: T; label: string }[]; onChange: (v: T) => void }) {
  return (
    <select className="field appearance-none" value={String(value)} onChange={(e) => onChange((typeof value === "number" ? Number(e.target.value) : e.target.value) as T)}>
      {options.map((o) => (
        <option key={String(o.value)} value={String(o.value)}>
          {o.label}
        </option>
      ))}
    </select>
  );
}

export function Slider({ value, min, max, step = 1, unit = "", onChange, format }: { value: number; min: number; max: number; step?: number; unit?: string; onChange: (v: number) => void; format?: (v: number) => string }) {
  return (
    <div className="flex items-center gap-3">
      <input type="range" min={min} max={max} step={step} value={value} onChange={(e) => onChange(Number(e.target.value))} />
      <span className="w-14 text-right font-mono text-[12px] tabular-nums text-ink-300">{format ? format(value) : `${Math.round(value * 100) / 100}${unit}`}</span>
    </div>
  );
}

export function Segmented<T extends string>({ value, options, onChange, label }: { value: T; options: { value: T; label: ReactNode; name?: string }[]; onChange: (v: T) => void; label?: string }) {
  return (
    <div role="group" aria-label={label} className="flex gap-1 rounded-[10px] bg-ink-850 p-1 ring-1 ring-line">
      {options.map((o) => (
        <button key={o.value} aria-label={o.name} aria-pressed={o.value === value} onClick={() => onChange(o.value)} className={`flex-1 whitespace-nowrap rounded-md px-3 py-2 text-[12px] font-medium transition-colors ${o.value === value ? "bg-ink-700 text-fg" : "text-ink-300 hover:text-fg"}`}>
          {o.label}
        </button>
      ))}
    </div>
  );
}

export function Toggle({ checked, onChange, label }: { checked: boolean; onChange: (v: boolean) => void; label: string }) {
  return (
    <button role="switch" aria-checked={checked} onClick={() => onChange(!checked)} className="flex w-full items-center justify-between py-1 text-left">
      <span className="text-[13px]">{label}</span>
      <span className={`relative h-6 w-10 shrink-0 rounded-full transition-colors ${checked ? "bg-brand-500" : "bg-ink-600"}`}>
        <span className={`absolute left-1 top-1 h-4 w-4 rounded-full shadow-sm transition-transform ${checked ? "translate-x-4 bg-knob" : "translate-x-0 bg-white"}`} />
      </span>
    </button>
  );
}

export function ColorField({ value, onChange }: { value: string; onChange: (v: string) => void }) {
  return (
    <div className="flex items-center gap-3">
      <input type="color" value={rgb(value)} onChange={(e) => onChange(withAlphaOf(e.target.value, value))} />
      <input className="field !w-28 font-mono text-[12px] uppercase" value={rgb(value)} onChange={(e) => /^#[0-9a-f]{6}$/i.test(e.target.value) && onChange(withAlphaOf(e.target.value, value))} />
    </div>
  );
}

export function Advanced({ children }: { children: ReactNode }) {
  const [open, setOpen] = useState(false);
  return (
    <div className="rounded-lg ring-1 ring-line">
      <button onClick={() => setOpen(!open)} className="flex h-8 w-full items-center justify-between px-3 text-[12px] font-medium text-ink-300 transition-colors hover:text-fg" aria-expanded={open}>
        Advanced
        <ChevronDown size={16} strokeWidth={1.5} className={`transition-transform ${open ? "rotate-180" : ""}`} />
      </button>
      {open && <div className="space-y-4 border-t border-line p-3">{children}</div>}
    </div>
  );
}

export function FileButton({ label, name, onPick, onClear, icon }: { label: string; name?: string | null; onPick: () => void; onClear?: () => void; icon?: ReactNode }) {
  return (
    <div className="flex items-center gap-2">
      <button className="btn flex-1 justify-start overflow-hidden" onClick={onPick}>
        {icon ?? <ImageIcon size={16} strokeWidth={1.5} />}
        <span className="truncate">{name || label}</span>
      </button>
      {name && onClear && (
        <button className="btn btn-ghost !px-2" onClick={onClear} title="Remove" aria-label="Remove">
          <X size={16} strokeWidth={1.5} />
        </button>
      )}
    </div>
  );
}
