# Architecture

WordPop Studio is a Rust workspace plus a React interface, packaged with Tauri. The core idea is that
**one description of a video drives both the preview and the export**, so there is no second code path
that can drift.

## From a template to a frame

```
template (JSON) ──┐
questions (words, │   compose::build_project        Timeline          Renderer
photos, flags)  ──┴─► scenes with data bound ──────► frames at 30 fps ──► RGBA pixels
                       counter, cut-outs                                   │
                                                                           ├─► preview canvas (raw bytes over IPC)
                                                                           └─► FFmpeg encoder ──► MP4
                                                      audio plan ──► FFmpeg mix ──┘
```

1. **Template.** A template is data: intro, item and outro scenes. The item scenes (a question and its
   answer) are repeated once per question. Elements are text, images, shapes and timers, with
   animations and a transition into each scene.
2. **Compose.** `crates/compose` merges the questions into the template (`project_from_template`), fills
   `{{word}}`-style placeholders, numbers the questions for the `1/3` counter, binds photo paths, and
   swaps in a background-removed copy of a photo when requested.
3. **Timeline.** Scene durations and transitions become a frame-accurate timeline.
4. **Render.** `crates/graphics` draws a frame on the CPU: shapes, images (with crop and fit), text
   with shaping, timers and transitions. It is deterministic, so a frame depends only on its inputs.
5. **Preview.** The app asks the same renderer for a single frame and receives raw RGBA over Tauri IPC.
   While paused, frames use export quality; during playback a cheaper resampling mode keeps it smooth.
6. **Export.** `crates/rendering` renders frames on a small thread pool, pipes them to FFmpeg for H.264
   encoding, mixes the audio plan (music, ticks, reveal, closing sound) and verifies the result.

## Answer in the timer's place

In the built-in templates the answer scene is a copy of the question scene without its animations,
with the timer replaced by the word and its pronunciation. Nothing moves except what changes, which
keeps the viewer's eye on the photo. The answer scene lasts one second by default; the length is
just the scene's duration, so the interface and the JSON import change it like any other setting. The transformation lives in `continuous_answer`
(`crates/project/src/builtin/templates.rs`).

## Roles, not coordinates

The settings panels never touch scenes directly. They edit elements by role name (`Title`, `Photo`,
`Timer`, `Word`, …) through helpers in `apps/desktop/src/lib/design.ts`. Any template that uses the
same names works with every panel, which is why new templates need no interface changes.

## One template, any shape

Templates are authored once (the built-in ones at 1080 × 1920). `crates/project/src/reflow.rs`
(`fit_to_canvas`, exposed to the interface as `fit_templates`) returns the template laid out for any
canvas. It is a pure function of the template and the target size:

- same shape, other resolution: every position, size and pixel quantity is multiplied;
- same orientation, other proportions: the design is scaled to fit and shapes touching an edge are
  extended to the new edge;
- other orientation (9:16 ⇄ 16:9): elements are placed again by role. Header (`Flag`, `Badge`, `Label`,
  `Progress`), photo group (`Photo`, `Photo card`, `Photo tape`), `Title`, the timer / answer slot,
  the closing block, and everything else (decorations) keeping its relative place. The canvas area is the
  size unit, so a 9:16 and a 16:9 canvas with the same pixel count keep their font sizes.

Colours, fonts, timing, animations and audio are not touched, and the renderer draws at the target size,
so quality does not depend on the size the template was authored in. The interface calls it when a format
is chosen, a template is opened or a JSON job is built.

## Interface

- `apps/desktop/src/store.ts` is a Zustand store holding the template, the list of questions and an
  undo history. Edits go through Immer.
- `apps/desktop/src/components/Preview.tsx` measures its stage and asks for frames at the exact device
  pixel size, so the canvas is never stretched.
- `apps/desktop/src-tauri/src/lib.rs` builds the native menu bar; menu items emit events the
  interface handles.

## Thumbnails

A template may carry a `thumbnail` design (`crates/core/src/thumbnail.rs`): a horizontal and a vertical blueprint
scene, the title box and style, and the number of photo slots. It is made of the same elements as a video
scene, so no new renderer exists. `compose::build_thumbnail` fills it (the title, one text element per word so chosen
words can have their own colour, broken into balanced lines at the largest size that fits; the photos
of the chosen questions into the image elements bound to `frame1`…`frameN`, the video's flag) and
`compose::render_thumbnail` draws it at rest with the video's renderer. The interface asks for it through
`render_thumbnail` (live preview and the template gallery) and `export_thumbnail` (full-size JPEG).

`ThumbnailDesign.link` records the look of the video the design was made for (heading font, title colour, timer
accent, background). `compose::follows` compares it with the template being edited and `build_thumbnail` applies
only the differences, so the thumbnail follows the user's edits without a second set of settings.

`crates/compose/src/checks.rs` holds the checks shown before an export (`check_video`) and beside a thumbnail
(`check_thumbnail`, `guides`). Text fitting uses the renderer's own shaper, so a predicted shrink is the real one.
The Tauri commands `check_export` and `check_thumbnail_request` add what needs the app's state (FFmpeg, the save
folder, missing sounds through the export preflight).

Adding a thumbnail to another template means writing a `ThumbnailDesign` for it in
`crates/project/src/builtin/thumbnails.rs` and setting `thumbnail: Some(…)`; the dialog, the gallery mark and the
export need no changes. A template without one is simply marked as having no thumbnail style yet.

## Optional background removal

`crates/compose/src/cutout.rs` runs a small Swift helper (compiled once into the cache) that uses
Apple's Vision foreground segmentation, or a user-supplied command such as `rembg`. Results are cached
by file identity. Failures fall back to the original photo.

## Principles

- Offline: no network calls in the render path.
- Deterministic: same input, same video.
- No generative AI: the app arranges and animates what you give it.
- Everything is data: templates and projects are JSON and can be shared and versioned.
