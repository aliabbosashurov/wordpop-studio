import { Music2, Play, Square } from "lucide-react";
import { useEffect, useState } from "react";
import * as D from "../lib/design";
import { playSound, stopSound } from "../lib/audition";
import { absRef, AUDIO_EXT, baseName, refOf } from "../lib/files";
import { api, fileUrl, pickFile } from "../lib/ipc";
import { useStudio } from "../store";
import type { AssetRef } from "../types/generated/AssetRef";
import { Field, Section, Slider } from "./controls";

const titleCase = (s: string) => s.replace(/-/g, " ").replace(/^./, (c) => c.toUpperCase());

/**
 * Picks a sound and lets you hear it: choosing an entry plays it right away
 * (so arrowing through the list auditions each one) and the button replays or
 * stops it. No need to start the video preview.
 */
function SoundPicker({ label, kind, categories, value, onChange }: { label: string; kind: "sound" | "music"; categories?: string[]; value?: AssetRef; onChange: (r: AssetRef | null) => void }) {
  const { assets, info } = useStudio();
  const [playing, setPlaying] = useState(false);
  const all = assets.filter((a) => a.kind === kind && a.status.type === "ok");
  const shown = categories ? all.filter((a) => categories.includes(a.category)) : all;
  const groups = (categories ?? [...new Set(all.map((a) => a.category))]).map((c) => ({ c, items: shown.filter((a) => a.category === c) })).filter((g) => g.items.length);
  const current = value ? all.find((a) => a.path === value.path && a.scope === value.scope) : undefined;
  const inList = current && shown.includes(current);
  const urlOf = (r: AssetRef) => fileUrl(r.scope === "absolute" ? r.path : `${r.scope === "builtin" ? info?.paths.builtinAssets : info?.libraryDir}/${r.path}`);
  const play = async (r?: AssetRef) => {
    if (!r) return;
    if (r.scope === "absolute") await api.allowFile(r.path).catch(() => undefined);
    playSound(urlOf(r), { maxMs: kind === "music" ? 10_000 : 0, onStop: () => setPlaying(false) });
    setPlaying(true);
  };
  useEffect(() => stopSound, []);
  return (
    <Field label={label}>
      <div className="flex gap-2">
        <select
          className="field min-w-0 flex-1 appearance-none"
          value={value ? (inList ? `${value.scope}:${value.path}` : "custom") : "none"}
          onChange={async (e) => {
            const v = e.target.value;
            if (v === "none") return stopSound(), onChange(null);
            if (v === "custom") return;
            if (v === "browse") {
              const f = await pickFile("Audio", AUDIO_EXT);
              if (!f) return;
              onChange(absRef(f));
              return void play(absRef(f));
            }
            const a = shown.find((x) => `${x.scope}:${x.path}` === v);
            if (a) {
              onChange(refOf(a));
              void play(refOf(a));
            }
          }}
        >
          <option value="none">None</option>
          {value && !inList && <option value="custom">{current?.displayName ?? baseName(value.path)}</option>}
          {groups.map((g) => (
            <optgroup key={g.c} label={titleCase(g.c || "Other")}>
              {g.items.map((a) => (
                <option key={a.id} value={`${a.scope}:${a.path}`}>{a.displayName}</option>
              ))}
            </optgroup>
          ))}
          <option value="browse">Choose a File…</option>
        </select>
        <button className="btn !w-7 shrink-0 !p-0" disabled={!value} title={playing ? "Stop" : "Listen"} aria-label={playing ? "Stop" : "Listen"} onClick={() => (playing ? stopSound() : void play(value))}>
          {playing ? <Square size={16} /> : <Play size={16} className="translate-x-px" />}
        </button>
      </div>
    </Field>
  );
}

export function AudioSection() {
  const { template: t, edit } = useStudio();
  const music = t!.music[0];
  const reveal = D.revealClip(t!);
  const timer = D.first(t!, "Timer");
  const sounds = timer?.content.type === "timer" ? timer.content.sounds : undefined;
  const hasWord = D.hasRole(t!, "Word");
  const closing = D.closingClip(t!);
  const summary = [music && "Music", sounds?.tick && "Tick", reveal && "Reveal", closing && "Closing"].filter(Boolean).join(" · ") || "Silent";
  return (
    <Section icon={<Music2 size={16} />} title="Audio" summary={summary}>
      <SoundPicker label="Background music" kind="music" value={music?.source} onChange={(r) => edit((d) => D.setMusic(d, r, d.music[0]?.volume ?? 0.35))} />
      {music && <Field label="Music volume"><Slider value={music.volume} min={0} max={1} step={0.05} format={(v) => `${Math.round(v * 100)}%`} onChange={(v) => edit((d) => d.music[0] && (d.music[0].volume = v))} /></Field>}
      {timer && (
        <>
          <SoundPicker label="Countdown tick" kind="sound" categories={["timer", "countdown"]} value={sounds?.tick} onChange={(r) => edit((d) => D.eachTimer(d, (x) => (x.sounds.tick = r ?? undefined)))} />
          <SoundPicker label="Time's up" kind="sound" categories={["countdown", "general"]} value={sounds?.finish} onChange={(r) => edit((d) => D.eachTimer(d, (x) => (x.sounds.finish = r ?? undefined)))} />
        </>
      )}
      {t!.outro.length > 0 && <SoundPicker label="Closing Screen Sound" kind="sound" value={closing?.source} onChange={(r) => edit((d) => D.setClosingSound(d, r, closing?.volume ?? 0.5))} />}
      {hasWord && <SoundPicker label="Answer reveal" kind="sound" categories={["answer-reveal", "general", "camera"]} value={reveal?.source} onChange={(r) => edit((d) => D.setRevealSound(d, r, reveal?.volume ?? 0.8))} />}
    </Section>
  );
}

