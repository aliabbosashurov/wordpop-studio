/**
 * Appearance. The default is Auto: the app follows the macOS appearance and
 * switches while it is running (Apple, dark-mode.md). Light and Dark are an
 * optional override.
 */
export type Mode = "auto" | "light" | "dark";
const KEY = "wordpop.appearance";
const query = () => window.matchMedia("(prefers-color-scheme: light)");

export function loadMode(): Mode {
  try {
    const v = localStorage.getItem(KEY);
    return v === "light" || v === "dark" ? v : "auto";
  } catch {
    return "auto";
  }
}

const resolve = (mode: Mode) => (mode === "auto" ? (query().matches ? "light" : "dark") : mode);

let stop: (() => void) | undefined;

export function applyMode(mode: Mode) {
  stop?.();
  const set = () => (document.documentElement.dataset.theme = resolve(mode));
  set();
  if (mode === "auto") {
    const q = query();
    q.addEventListener("change", set);
    stop = () => q.removeEventListener("change", set);
  }
  try {
    if (mode === "auto") localStorage.removeItem(KEY);
    else localStorage.setItem(KEY, mode);
  } catch {
    /* storage unavailable: the choice just won't persist */
  }
}

export const nextMode = (m: Mode): Mode => (m === "auto" ? "light" : m === "light" ? "dark" : "auto");
export const modeLabel = (m: Mode) => (m === "auto" ? "Appearance: Automatic (follows macOS)" : m === "light" ? "Appearance: Light" : "Appearance: Dark");
