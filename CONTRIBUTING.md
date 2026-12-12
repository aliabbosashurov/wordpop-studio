# Contributing to WordPop Studio

Thanks for taking the time. This guide explains how to get a working copy, how the code is organised
and what a good pull request looks like. For anything not covered here, open an issue and ask.

## Ground rules

- **Offline and deterministic.** The same template and input must always produce the same video, with no
  network calls and no generative models in the render path. Optional local tools (such as background
  removal) are fine; required cloud services are not.
- **One renderer for preview and export.** Do not add visual logic that exists only in the preview or only in
  the export. If the editor shows it, the exporter must produce it.
- **Be kind.** See the [Code of Conduct](CODE_OF_CONDUCT.md).

## Getting set up

You need macOS 13+, the Rust toolchain (1.90 or newer), Node.js 20+, [pnpm](https://pnpm.io) and FFmpeg
(`brew install ffmpeg`).

```sh
git clone https://github.com/aliabbosashurov/wordpop-studio.git
cd wordpop-studio
pnpm install
pnpm dev
```

`pnpm dev` starts the app in **release mode**. Debug builds of the renderer are roughly ten times slower,
which makes previews and exports unusable.

### Checks to run before you push

```sh
cargo test --workspace   # Rust tests; the export tests need FFmpeg and skip themselves without it
pnpm typecheck           # TypeScript
pnpm test                # frontend tests (Vitest)
```

## How the repository is laid out

| Path | What lives there |
| --- | --- |
| `crates/core` | Composition model shared by every crate |
| `crates/animation`, `crates/graphics` | Animation evaluation and the CPU rasterizer |
| `crates/project` | Project bundles, built-in templates, CSV batch |
| `crates/compose` | Template + questions → renderable project; background removal |
| `crates/media`, `crates/rendering` | FFmpeg integration and the export pipeline |
| `apps/desktop/src-tauri` | Tauri shell: IPC commands, menu bar, app state |
| `apps/desktop/src` | React interface (Zustand store, Tailwind CSS) |
| `assets/` | Fonts, flags, sounds and exported template examples |

[docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) explains how a frame gets from a template to the screen.

TypeScript types under `apps/desktop/src/types/generated` are produced from the Rust structs. After
changing a serialisable Rust type, run `pnpm bindings` and commit the result.

## Adding or changing a template

Built-in templates live in `crates/project/src/builtin/templates.rs`. The settings panels find
elements by **name**, so keep these roles:

| Name | Role |
| --- | --- |
| `Title` | The question text |
| `Photo`, `Photo card` | The image slot and anything drawn behind it (hidden for cut-outs) |
| `Timer` | The countdown |
| `Word`, `Pronunciation` | The answer |
| `Headline`, `Call to action` | The closing screen |
| `Flag`, `Progress` | Language flag and the `1/3` counter (added automatically) |

Layout rules, so videos look right inside vertical-video apps (Reels, Shorts, TikTok):

- The canvas is 1080 × 1920. Keep important content between about y = 200 and y = 1560, and keep the
  right-hand edge clear in the lower half.
- Text must stay readable on a phone: titles around 84 px, the answer around 120 px, nothing below 32 px.

To see your changes without launching the app, render every template to a contact sheet with safe-area
guides:

```sh
cargo run --release -p wordpop-rendering --example template_sheet        # writes /tmp/template_sheet_*.png
cargo run --release -p wordpop-rendering --example format_sheet horizontal  # every template at 16:9 (or `vertical`, or `WxH`)
```

Templates are written once for 1080 × 1920; `wordpop_project::reflow` lays them out for other sizes, so a new
design should use the standard element names (`Title`, `Photo`, `Timer`, `Word`, …) and needs no 16:9 variant.

Add a test if you add behaviour, and regenerate the JSON examples with
`cargo run -p wordpop-project --example export_builtins`.

## Sounds, fonts and images

Only add material you have the right to redistribute, and say where it came from in your pull request.
Prefer your own recordings or CC0 sources. Do not commit anything from a licence that forbids
redistribution.

## Commits and pull requests

- Keep each pull request focused on one change.
- Write commit messages in the imperative, with a short prefix that names the area, for example
  `feat(project): add Polaroid template` or `fix(media): handle missing ffprobe`.
- Describe *why* in the pull request, and include a screenshot or a short clip for anything visual.
- Make sure the three checks above pass before you open the pull request.

## Reporting bugs and requesting features

Use the issue templates. For bugs, the most useful details are your macOS version, the FFmpeg version
(`ffmpeg -version`), the steps to reproduce and, if it is visual, a screenshot. Security problems should
not go in public issues; see [SECURITY.md](SECURITY.md).
