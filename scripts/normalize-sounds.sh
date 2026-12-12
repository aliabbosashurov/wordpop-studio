#!/usr/bin/env bash
# Brings every bundled sound effect to a consistent level, so any sound picked in the Audio section
# sits right in the mix at its default volume (and none needs the slider to be usable).
#
# Per folder: the loudest 50 ms window is raised or lowered to a target ("rms"), but the peak is never
# allowed above a ceiling, so short clicks stay clean. Both are in dBFS. Files already within 0.5 dB of
# their target are left alone, so the script can be run again safely (e.g. after generate-builtin-sounds.sh).
#
#   scripts/normalize-sounds.sh            # apply
#   scripts/normalize-sounds.sh --dry-run  # only print the plan
set -euo pipefail
cd "$(dirname "$0")/../assets/sounds"
dry=0; [ "${1:-}" = "--dry-run" ] && dry=1

#            rms  ceiling   (why)
target() { case "$1" in
  timer)         echo "-30 -12" ;; # repeats every second: a soft tick, never a hit
  countdown)     echo "-22 -6"  ;; # "time's up": clearly audible
  answer-reveal) echo "-20 -5"  ;; # the payoff: the most present effect
  transitions)   echo "-24 -8"  ;; # whooshes are broadband, so they feel louder than their level
  camera)        echo "-22 -6"  ;;
  *)             echo "-22 -6"  ;;
esac; }

for f in */*; do
  dir=${f%%/*}
  read -r rms ceil < <(target "$dir")
  stats=$(ffmpeg -nostats -i "$f" -af astats=measure_overall=Peak_level+RMS_peak:measure_perchannel=none -f null - 2>&1)
  peak=$(sed -n 's/.*Peak level dB: //p' <<<"$stats" | tail -1)
  loud=$(sed -n 's/.*RMS peak dB: //p' <<<"$stats" | tail -1)
  gain=$(awk -v p="$peak" -v l="$loud" -v r="$rms" -v c="$ceil" 'BEGIN{a=r-l; b=c-p; print (a<b?a:b)}')
  skip=$(awk -v g="$gain" 'BEGIN{print (g<0.5 && g>-0.5)?1:0}')
  printf '%-34s peak %7.1f  rms %7.1f  gain %+6.1f dB%s\n' "$f" "$peak" "$loud" "$gain" "$([ "$skip" = 1 ] && echo '  (ok)')"
  [ "$skip" = 1 ] || [ "$dry" = 1 ] && continue
  tmp="$f.tmp.${f##*.}"
  case "$f" in
    *.mp3) enc=(-c:a libmp3lame -q:a 2) ;;
    *)     enc=(-c:a pcm_s16le) ;;
  esac
  ffmpeg -v error -y -i "$f" -af "volume=${gain}dB,alimiter=limit=0.98:level=disabled" "${enc[@]}" "$tmp"
  mv "$tmp" "$f"
done
