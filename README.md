<div align="center">

<img src="docs/images/logo.png" alt="WordPop Studio logo" width="128" height="128">

# WordPop Studio

**Vertical vocabulary quiz videos from a word and a photo.**<br>
Offline, on your Mac. Exports 9:16 video for Instagram Reels, YouTube Shorts, TikTok and any other vertical feed.

[![Release](https://img.shields.io/github/v/release/aliabbosashurov/wordpop-studio?style=flat-square&color=F5B63D)](https://github.com/aliabbosashurov/wordpop-studio/releases/latest)
[![License: MIT](https://img.shields.io/badge/license-MIT-2f2f33?style=flat-square)](LICENSE)
[![Platform](https://img.shields.io/badge/macOS-13%2B-2f2f33?style=flat-square&logo=apple&logoColor=white)](#install)
[![Built with Tauri](https://img.shields.io/badge/Tauri-2-2f2f33?style=flat-square&logo=tauri&logoColor=white)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-1.90%2B-2f2f33?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org)

[Download](https://github.com/aliabbosashurov/wordpop-studio/releases/latest) ·
[Features](#features) ·
[Quick start](#quick-start) ·
[Build from source](#build-from-source) ·
[Contributing](CONTRIBUTING.md)

<br>

<img src="docs/images/screenshot-editor.png" alt="WordPop Studio editor with the Bold Poster template, live preview and language picker" width="900">

</div>

<br>

## What it is

WordPop Studio turns a list of words into short quiz videos: a photo, the question *"What is this
called?"*, a countdown, then the answer with its pronunciation. You pick a template, drop in the
photos and words, and export a 9:16 MP4 that is ready to upload to any vertical-video platform.

It is a desktop app, not a web service. Rendering happens on your machine, nothing is uploaded, and
there is no generative AI in the pipeline: every frame is composed from the template, your photos and
your text.

## Features

**Videos**
- One video can hold any number of questions. Each has its own word, pronunciation and photo, and a
  counter (`1/3`, `2/3`, `3/3`) shows where the viewer is.
- The answer appears where the countdown was, so the picture never jumps. It stays for 1.5 seconds by
  default; you can change that from half a second to five in steps of 0.1.
- A language flag in the corner tells viewers which language the vocabulary is in. Ten flags are included.
- Layouts keep every important element inside the safe area that vertical-video apps (Reels, Shorts,
  TikTok) leave free, away from the buttons and captions drawn on top.
- Export is 1080 × 1920, 30 fps, H.264 MP4.

**Templates**
- Eleven built-in designs, each fully editable: colours, fonts, sizes, timer style, entrance
  animation, background and layout. Save your changes as your own template.
- Import and export templates as JSON, duplicate and rename them.

**Photos**
- Optional background removal that cuts the main object out and places it on the video background.
  It uses Apple's Vision framework on your Mac, so photos never leave the device. Skip it for PNGs
  that are already transparent.

**Sound**
- Background music, countdown tick, "time's up", answer reveal and a closing sound.
- About 60 built-in effects, and a play button next to every picker so you can listen before you choose.

**Workflow**
- Preview is rendered by the same code as the export, so what you see is what you get.
- Create many videos at once from pasted JSON (handy with an AI assistant) or from a CSV file.
- Undo and redo, a native menu bar with shortcuts, and an interface that follows the macOS
  appearance.

<div align="center">
<img src="docs/images/screenshot-templates.png" alt="Template gallery with eleven built-in designs" width="900">
</div>

## Install

1. Download the latest `.dmg` from the [Releases page](https://github.com/aliabbosashurov/wordpop-studio/releases/latest)
   and drag **WordPop Studio** into your Applications folder.
2. Install FFmpeg, which does the video encoding:

   ```sh
   brew install ffmpeg
   ```

3. The app is not notarized yet. The first time you open it, right-click it and choose **Open**.
   If macOS still blocks it, run `xattr -dr com.apple.quarantine "/Applications/WordPop Studio.app"`.

**Requirements:** macOS 13 or later. The published build is for Apple Silicon. Background removal
needs the Xcode Command Line Tools (`xcode-select --install`) the first time you use it.

## Quick start

1. Open the app and pick a template from the button next to the logo.
2. In **Answers**, type the word and pronunciation, then add a photo. Use **Add Question** for more.
3. Check the result with **Question**, **Answer** and **Full Video** above the preview.
4. Choose a language flag, a timer style, how long the answer stays and the sounds in the panel on the right.
5. Press **Export Video**. The MP4 lands in
   `~/Library/Application Support/WordPop Studio/Exports`.

### Create videos from JSON

**Create → From JSON** (`⌘J`) opens a window with a complete sample that already contains your current
settings. Edit it, or paste JSON from an assistant, and press **Create**.

```json
{
  "template": "Neon Night",
  "flag": "de",
  "countdownSeconds": 3,
  "answerSeconds": 1.5,
  "closing": {
    "headline": "How many did you get right?",
    "callToAction": "Follow for a new word every day"
  },
  "videos": [
    {
      "name": "Fruits 1",
      "entries": [
        { "word": "Apple", "pronunciation": "/ˈæp.əl/", "image": "/path/to/apple.jpg", "removeBackground": true },
        { "word": "Banana", "pronunciation": "/bəˈnɑː.nə/", "image": "/path/to/banana.png" }
      ]
    }
  ]
}
```

The window validates the JSON as you type, warns about image paths that do not exist, and has
pickers for the template, language and photos. **Copy Instructions for AI** puts a ready-made prompt on
the clipboard.

### Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Space` | Play or pause the preview |
| `⌘1` / `⌘2` | Show the question / the answer |
| `⌘Z` / `⇧⌘Z` | Undo / redo |
| `⌘J` | Create videos from JSON |
| `⇧⌘B` | Batch from CSV |
| `⌘S` | Save as template |
| `⌘E` | Export video |

<div align="center">
<img src="docs/images/screenshot-audio.png" alt="Audio settings with a listen button next to every sound picker" width="900">
</div>

## Build from source

You need the Rust toolchain (1.90 or newer), Node.js 20+, [pnpm](https://pnpm.io) and FFmpeg.

```sh
git clone https://github.com/aliabbosashurov/wordpop-studio.git
cd wordpop-studio
pnpm install

pnpm dev      # run the app in release mode (debug builds are far too slow for rendering)
pnpm build    # produce WordPop Studio.app and a .dmg in target/release/bundle
```

Run the checks:

```sh
cargo test --workspace   # engine, project and export tests (export tests need FFmpeg)
pnpm typecheck           # TypeScript
pnpm test                # frontend unit tests
```

## How it works

A template is plain JSON: scenes made of text, images, shapes and timers, with animations and
transitions. The questions you enter are merged into it, the result is laid out on a timeline, and a
CPU renderer draws each frame. FFmpeg mixes the sound and encodes the video. The live preview calls the
same renderer, which is why it matches the export frame for frame.

Everything is deterministic and offline, so the same input always produces the same video.

| Crate | Responsibility |
| --- | --- |
| [`core`](crates/core) | The composition model: projects, scenes, elements, templates |
| [`animation`](crates/animation) | Easing curves, element animations and transitions |
| [`graphics`](crates/graphics) | CPU rasterizer for shapes, images, text and timers |
| [`assets`](crates/assets) | Asset library: scanning, metadata, thumbnails |
| [`project`](crates/project) | Projects, built-in templates, CSV batch |
| [`compose`](crates/compose) | Builds a project from a template and questions; background removal |
| [`media`](crates/media) | FFmpeg discovery, audio mixing, encoding, verification |
| [`rendering`](crates/rendering) | Export pipeline and queue |
| [`apps/desktop`](apps/desktop) | The Tauri shell and the React interface |

More detail is in [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

## Status

WordPop Studio is at version 0.1. The whole workflow works from photo to exported MP4, but expect
rough edges. The published build is macOS on Apple Silicon only. Bug reports and ideas are
welcome in the [issue tracker](https://github.com/aliabbosashurov/wordpop-studio/issues).

## Contributing

Pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first; it covers the setup, how to
add a template and what a good pull request looks like. By taking part you agree to follow the
[Code of Conduct](CODE_OF_CONDUCT.md). Security issues go through the process in
[SECURITY.md](SECURITY.md).

## License

The source code is released under the [MIT License](LICENSE). Fonts, flags and sound effects keep their
own licences; see [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
