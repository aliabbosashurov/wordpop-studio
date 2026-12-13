/** Ready-made sentences the user keeps in Settings: headlines for thumbnails and the question text shown in the video. */
export type ListKind = "thumbnailTitles" | "videoTitles";

export const DEFAULTS: Record<ListKind, string[]> = {
  thumbnailTitles: [
    "Only 1% can get all 10 right!",
    "Can you guess the word in 3 seconds?",
    "99% fail this English quiz!",
    "Only geniuses can pass this vocabulary test!",
    "How good is your English? Prove it!",
    "Guess the word before time runs out!",
    "This English quiz is harder than you think!",
    "Can you beat this 3-second English challenge?",
    "Only true English experts can pass this test!",
    "Think you know English? Take this challenge!",
  ],
  videoTitles: [
    "What is this called?",
    "Can you name this in English?",
    "Guess the word in 3 seconds!",
    "What do you call this in English?",
    "Do you know this word?",
  ],
};

const KEYS: Record<ListKind, string> = { thumbnailTitles: "wordpop.suggestions.titles", videoTitles: "wordpop.suggestions.video-titles" };

export function loadList(kind: ListKind): string[] {
  try {
    const raw = localStorage.getItem(KEYS[kind]);
    if (raw !== null) return (JSON.parse(raw) as unknown[]).filter((x): x is string => typeof x === "string");
  } catch {
    /* storage unavailable or damaged: start from the defaults */
  }
  return DEFAULTS[kind];
}

export function saveList(kind: ListKind, list: string[]) {
  try {
    localStorage.setItem(KEYS[kind], JSON.stringify(list));
  } catch {
    /* storage unavailable: the list just won't persist */
  }
}

/** One clean sentence per line: blank lines and doubled spaces are dropped. */
export const parseLines = (text: string): string[] => text.split(/\r?\n/).map((l) => l.replace(/\s+/g, " ").trim()).filter(Boolean);
