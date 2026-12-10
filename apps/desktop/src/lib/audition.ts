/** Plays one sound at a time so you can audition choices without starting the preview. */
let current: HTMLAudioElement | null = null;
let stopTimer = 0;

export function stopSound() {
  window.clearTimeout(stopTimer);
  current?.pause();
  current = null;
}

/** Starts `url` (stopping whatever played before). Long tracks are cut after `maxMs`. */
export function playSound(url: string, opts: { volume?: number; maxMs?: number; onStop?: () => void } = {}): void {
  stopSound();
  const audio = new Audio(url);
  audio.volume = opts.volume ?? 0.9;
  current = audio;
  const done = () => {
    if (current === audio) current = null;
    opts.onStop?.();
  };
  audio.addEventListener("ended", done);
  audio.addEventListener("pause", done);
  audio.addEventListener("error", done);
  void audio.play().catch(done);
  if (opts.maxMs) stopTimer = window.setTimeout(() => audio.pause(), opts.maxMs);
}
