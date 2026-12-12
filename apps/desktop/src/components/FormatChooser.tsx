import { FORMAT_LIST, type FormatInfo } from "../lib/format";
import { useStudio } from "../store";

/** A small outline of the video's shape. */
function Shape({ f }: { f: FormatInfo }) {
  const h = 40;
  return <span className="block shrink-0 rounded-[6px] border-2 border-current" style={{ height: h, width: Math.round((h * f.width) / f.height) }} />;
}

/**
 * Shown in the preview area on launch: pick the video's shape and the preview appears.
 * The shape can be changed again from the preview.
 */
export function FormatChooser() {
  const setFormat = useStudio((s) => s.setFormat);
  return (
    <div role="group" aria-label="Video shape" className="flex h-full min-w-0 flex-col items-center justify-center gap-3 px-6 pb-6 pt-14">
      {FORMAT_LIST.map((f) => (
        <button
          key={f.id}
          onClick={() => void setFormat(f.id)}
          className="flex h-[72px] w-[300px] items-center gap-5 rounded-xl bg-ink-850 px-6 text-left ring-1 ring-line transition-colors hover:bg-ink-800 hover:ring-2 hover:ring-brand-500 focus-visible:outline focus-visible:outline-2 focus-visible:outline-brand-500"
        >
          <span className="flex w-10 justify-center text-ink-300"><Shape f={f} /></span>
          <span className="text-[16px] font-medium">{f.name} <span className="font-mono text-[14px] text-ink-300">({f.ratio})</span></span>
        </button>
      ))}
    </div>
  );
}
