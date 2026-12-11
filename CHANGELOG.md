# Changelog

All notable changes are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and the project uses [Semantic Versioning](https://semver.org/).

## [0.2.0] - 2026-12-11

### Added
- Emoji in any text (title, closing screen, words) now render in color in the preview and the export.
- Export dialog to choose the output folder and file name. The folder is remembered between launches. JSON
  accepts `outputDir` and `fileName` (`{name}`, `{n}`, `{project}`, `{date}`), and the CSV dialog has the same fields.
- Per-answer image fit (Fill, Fit, Stretch) in the Answers panel and as `fit` on each JSON entry.

### Changed
- The answer stays on screen for 1.5 seconds by default, and the time can be set in steps of 0.1 seconds.
- The size slider for photos is always visible and has a wider range.
- The preview builds the video once per edit instead of once per frame, so playback sends far less data.
- Answer thumbnails show the background-removed photo when that option is on.

### Fixed
- "Show in Finder" works for videos exported to a custom folder.
- Photos with the background removed now follow the chosen fit instead of always being shown whole.

## [0.1.0] - 2026-12-10

First public release.

### Added
- macOS desktop app (Tauri 2, React) with a live 9:16 preview that uses the same renderer as the export.
- Eleven built-in templates: Clean Educational, Modern Minimal, Playful Vocabulary, Neon Night, Bold Poster,
  Sunset Glow, Ocean Deep, Midnight Gold, Polaroid, Split Screen and Aurora Glass.
- Several questions per video, each with its own word, pronunciation and photo, and a `1/3` style counter.
- Language flag for ten languages, styled per template.
- Countdown timer in several styles, with the answer appearing in the timer's place. The answer stays on
  screen for one second by default and the time is adjustable (Timer panel, or `answerSeconds` in JSON).
- Optional background removal for photos using Apple's on-device Vision framework.
- Audio: background music, countdown tick, "time's up", answer reveal and closing sounds, about 60 built-in
  effects, and a play button next to every sound picker.
- Create videos from pasted JSON, or in bulk from a CSV file.
- H.264 MP4 export at 1080×1920, 30 fps, through FFmpeg, with output verification.
- Layouts that keep text and timers inside the safe area common to Instagram Reels, YouTube Shorts and TikTok.
- Resizable settings panel, white mode that follows the system appearance, undo and redo, and a native
  menu bar with keyboard shortcuts.
- Every launch starts with a clean session; temporary caches are cleared at startup.

### Known limitations
- macOS only. The published installer is built for Apple Silicon and is not notarized.
- FFmpeg must be installed separately (`brew install ffmpeg`).

[0.1.0]: https://github.com/aliabbosashurov/wordpop-studio/releases/tag/v0.1.0
