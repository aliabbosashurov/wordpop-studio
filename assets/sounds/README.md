# Built-in sounds

Folders are the categories shown in the Audio section:

| Folder | Used for |
|---|---|
| `timer/` | countdown ticks (`tick`, `tick-wood`, `tick-blip`, clicks) |
| `countdown/` | "time's up" sounds |
| `answer-reveal/` | the moment the answer appears: dings, bells, cash, notifications |
| `transitions/` | whooshes (closing screen default: `whoosh-1.wav`) |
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
- Adding sounds: prefer your own recordings or clearly licensed (CC0 / similar) material, and note
  the source in your pull request.

## Levels

All effects are normalized by `scripts/normalize-sounds.sh` so that every sound is usable at its default
volume. Targets per folder (loudest 50 ms window, with a peak ceiling): timer ticks about -30 dBFS (peak
at most -12), countdown -22 (-6), answer reveal -20 (-5), transitions -24 (-8), camera and general -22 (-6).
Ticks repeat every second, so they are the softest; the answer reveal is the most present. Run the script
again after adding or regenerating a sound; it only touches files that are off target.
