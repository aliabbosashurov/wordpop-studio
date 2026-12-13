# Changelog

All notable changes are listed here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and the project uses [Semantic Versioning](https://semver.org/).

## [0.5.0] - 2026-12-13

### Added
- **Thumbnails.** **Create > Thumbnail** (`⌘T`, also in the File menu and the top bar) makes the cover image of a video from
  the chosen template: 1920 × 1080 for a long video, 1080 × 1920 for Reels, Shorts and TikTok, following the video's shape. Type
  one title and click the words that should stand out (they are laid out in up to three lines at the largest size that fits),
  choose which questions' photos fill the cards, and save a JPEG kept under YouTube's 2 MB limit. A template carries an optional
  thumbnail design (`Template.thumbnail`), so existing templates and files are unchanged. It is drawn by the video's own
  renderer, so the preview and the saved file agree.
- **Comic Pop**, **Modern Minimal** and **Claymation** have thumbnails: Comic Pop with pasted photo cards, comic lettering, a
  burst and the countdown ring; Modern Minimal white with black type, a red highlight and cascading cards; Claymation with a
  teal backdrop, chunky clay frames, a clay worm and googly-eyed blobs. The template gallery marks them and has a
  **Video / Thumbnail** switch that shows each thumbnail with your photos.
- **Thumbnail previews and checks.** The picture is shown at the sizes a viewer meets it at (phone feed, suggested sidebar,
  small; for Reels the feed and the 3:4 profile grid), with optional overlays of what apps cover or crop (YouTube's duration
  badge, Instagram's profile-grid crop). A checklist warns when the title sits under those areas, is too long to read, or
  there are no photos.
- **Match my video's look.** The thumbnail follows what you change on the video: the heading font, the title colour, the timer's
  accent colour and the background. Each template remembers the look its thumbnail was made for (`thumbnail.link`) and only
  what differs is applied. A switch in the dialog turns it off.
- **Settings** (gear in the top bar, `⌘,`): a large dialog with a menu on the left: Appearance (moved here from the top bar),
  Saving (the export folder), Thumbnail titles and Video titles. Each saved sentence is its own row with a delete button, Add
  makes a new one, and pasting several lines into a row adds them all.
- **Suggestions.** A lamp button with a shuffle button picks from your saved sentences: Thumbnail titles in the thumbnail
  dialog, Video titles (the question text, such as "What is this called?") in the **Title** section of a video.
- **Checks before exporting** in the export, spreadsheet and JSON dialogs: a question without a word or photo, a photo that
  cannot be found, a repeated word, a title or word so long its letters shrink, low-contrast text, a save folder that cannot be
  written to, FFmpeg missing, and sounds or fonts the video needs that are gone. Errors stop the export; warnings do not. The
  JSON dialog checks every video and names the one a problem belongs to.
- **From JSON** chooses sounds by name: `music`, `tickSound`, `timeUpSound`, `revealSound` and `closingSound` take a file name
  such as `whoosh-1.wav` (not a path; `"none"` is silence), with a picker for each in the window and the names listed in the AI
  instructions. A field the JSON leaves out keeps the open design's own value (flag, countdown, answer length, sounds), the
  export folder comes from Settings and the file name from the export dialog.
- Videos and thumbnails without a name of their own are numbered `video-001`, `video-002`, … and `thumbnail-001`, … in the save
  folder: one more than the highest number already there (or still queued), so a number is never reused.
- The app's icon sits beside the name in the top bar.

### Changed
- The Create dialogs (From JSON, Batch from CSV, Thumbnail) open at the same large size as Settings.
- Lighter previews: the thumbnail design is no longer sent along with the video for previews, checks and exports, and the
  thumbnail redraws without converting the whole template to JSON each time.
- Internal cleanup: one place for the renderer and asset folders in the app's commands, one layout structure shared by the
  thumbnail designs, and a few unused functions and comments removed.

### Fixed
- The side menu of Settings had a square corner at the bottom left of the rounded window.

## [0.4.0] - 2026-12-12

### Added
- Three new art-style templates: **Pixel Quest** (8-bit game world with a pixel font, hearts and a gold pixel frame),
  **Paper Cut** (layered craft paper, round photo on a coral disc) and **Comic Pop** (halftone dots, burst lines, ink outlines).
- Eight more art-style templates: **Cubism**, **Dada**, **Futurism**, **Pop Art**, **Ukiyo-e**, **Anime**, **Isometric**
  and **Claymation**, each with its own world, photo frame, timer, lettering and motion.
- A polygon shape (`ShapeKind::Polygon`, points as fractions of the element's box) for angular planes, waves, starbursts
  and isometric cubes. It scales, rotates and re-fits like every other shape; existing files are unchanged.
- "Petal" decoration name for drifting petals.
- Press Start 2P (SIL OFL) is bundled for the pixel look.
- `scripts/normalize-sounds.sh` levels every bundled sound effect.

### Changed
- Videos are alive from the first second. A final pass (`builtin/motion.rs`) adds quiet endless motion that carries over
  from the question into the answer without a jump: a slow push-in on the photo (designs without tape or studs on the
  photo), breathing glows (Neon Night, Aurora Glass, Sunset Glow, Midnight Gold, Cinema, Polaroid), calmer confetti
  (Playful), a pulsing "Follow" button on every closing screen, twinkling stars and drifting clouds (Pixel Quest),
  drifting clouds and turning paper scraps (Paper Cut), and turning burst lines and throbbing halftone (Comic Pop).
  Changing the entrance in the Animation panel keeps this motion. New "Cloud" decoration.
- Settings order: Title, Answers, Closing Screen, Typography, Language & Counter, then the rest.
- Title size, color and alignment, and the photo's zoom, focus and size, moved under Advanced.
- The pronunciation sits closer to the word in every template.
- Sound effects are balanced: the default tick, chime, time-up and whoosh were 5-10 dB too quiet and several others
  10-20 dB too loud. Ticks are the softest, the answer reveal the most present. The closing sound defaults to 70%.
- The preview's mute and back-to-start buttons are round like Play.

### Removed
- The Blueprint template.

## [0.3.0] - 2026-12-12

### Added
- Horizontal 16:9 (1920 × 1080) videos next to the vertical 9:16 ones, for long YouTube videos. On launch the
  preview asks for the shape (Vertical 9:16 or Horizontal 16:9), and a 9:16 / 16:9 switch above the preview changes it later.
- Templates adapt to the chosen shape instead of being copied: the layout is recomputed from element roles in
  Rust (`wordpop_project::reflow`), and pixel sizes (fonts, strokes, shadows, corners, timer thickness) follow
  the canvas. This also works for other sizes of the same shape (720p, 4K) without losing sharpness.
- JSON accepts `format` (`9x16` or `16x9`) for the whole file or per video, and the
  dialog has a Video shape picker.
- The template gallery shows every design in the chosen shape.
- Undo / Redo buttons in the top bar. Opening another template is now an undoable step.

### Changed
- Ocean Deep is removed. Polaroid now sits on deep green felt with cream type and a mustard pronunciation pill, so it no
  longer resembles Clean Educational.
- Two new templates: **Blueprint** (cyan linework on drafting blue, registration marks, a segmented gauge) and
  **Cinema** (a strip of 35 mm film in a dark theatre, projector light, a film-counter countdown).
- Internal: the built-in templates are split into `classic`, `looks`, `crafted`, `common` and `passes` modules with
  identical output; dead Tauri commands and unused workspace dependencies are removed; the workspace builds without
  warnings under `cargo clippy`.
- The answer's underline and pronunciation sit lower, so letters such as p, y and g no longer touch the line.

### Lighter
- The app bundle no longer ships the template JSON examples (the app builds its templates in code), and the release
  build uses full link-time optimisation and strips symbols. Riser and other unused sound effects are gone.

### Accessibility
- Dialogs are real dialogs: focus moves in, Tab stays inside, Esc closes and focus returns where it was.
- Icon-only buttons have names for VoiceOver; template actions also show when focused with the keyboard.
- Errors stay until dismissed; messages are announced. Export progress is exposed as a progress bar.
- Input edges meet 3:1 against the page in both appearances; sliders have a 20 px hit area; the settings
  panel can be resized with the arrow keys; the preview scrubber and shape switch are labelled.

### Fixed
- A thin black line along one edge of the preview (most visible on horizontal videos). The renderer rounds the
  frame to an even size and left the extra row or column black; the canvas now fills the frame exactly. The
  frame also sits on whole pixels over the design's own background. Exported videos were not affected.
- Choppy playback. Frames are drawn at most 1200 px on the long side while playing (paused frames stay full
  quality), a frame already on screen is not drawn again, and the playhead no longer re-renders the whole
  interface 60 times a second.
- Choosing the Progress Bar (or Digital) timer style reshapes the timer box instead of drawing the bar into a square.

### Removed
- Sounds: the riser category, `tick-tock`, `click-1`, `click-4`, `pop-1`, `typewriter`, `whoosh-2`, `whoosh-4`, `whoosh-air`,
  `cash-1/2/3/6`, `charge`, `data`, `inquiry-2`, `livechat`, `camera-1`, `camera-flash`, `camera-shot` and `shutter-1`.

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
