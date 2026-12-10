# Built-in sounds

Folders are the categories shown in the Audio section:

| Folder | Used for |
|---|---|
| `timer/` | countdown ticks (`tick`, `tick-wood`, `tick-tock`, `tick-blip`, clicks) |
| `countdown/` | "time's up" sounds |
| `answer-reveal/` | the moment the answer appears: dings, bells, cash, notifications |
| `transitions/` | whooshes (closing screen default: `whoosh-1.wav`) |
| `risers/` | build-ups |
| `camera/` | shutter / flash |
| `general/` | pops and everything else |

## Origin

- Synthesized by `scripts/generate-builtin-sounds.sh`, with no third-party material:
  `timer/tick*.wav`, `countdown/beep.wav`, `countdown/time-up.wav`, `answer-reveal/chime.wav`,
  `transitions/whoosh.wav`, `general/pop.wav`. Run the script to regenerate them.
- The remaining files are third-party recordings collected by the project owner and renamed
  (`kind-number`). They come from free sound libraries and individual creators; the original
  file names were not kept, so the exact licence of each is not recorded here. Treat them as
  "use as bundled" and do not extract them for use elsewhere. If you are an author and want a
  file removed, open an issue and it will be taken out.
- Two files from a paid library are deliberately **not** in the repository and are ignored by git
  (`risers/riser-sharp-2.mp3`, `transitions/whoosh-whip.mp3`).
- Adding sounds: prefer your own recordings or clearly licensed (CC0 / similar) material, and note
  the source in your pull request.
