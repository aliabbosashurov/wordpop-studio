#!/usr/bin/env bash
# Regenerates the built-in sound effects in assets/sounds/ with FFmpeg's
# signal generators. The sounds are synthesized (sine tones, filtered noise),
# so they are deterministic and free of third-party licensing.
set -euo pipefail
cd "$(dirname "$0")/../assets/sounds"
ff() { ffmpeg -hide_banner -loglevel error -y "$@"; }
OUT=(-ar 48000 -ac 2 -c:a pcm_s16le)

ff -f lavfi -i "sine=f=1800:d=0.06" -af "afade=t=out:st=0.004:d=0.05:curve=exp,volume=0.7" "${OUT[@]}" timer/tick.wav
ff -f lavfi -i "sine=f=1000:d=0.14" -af "afade=t=in:d=0.005,afade=t=out:st=0.08:d=0.06,volume=0.6" "${OUT[@]}" countdown/beep.wav
ff -f lavfi -i "sine=f=660:d=0.5" -f lavfi -i "sine=f=990:d=0.5" \
   -filter_complex "amix=inputs=2:normalize=0,afade=t=in:d=0.01,afade=t=out:st=0.25:d=0.25,volume=0.45" "${OUT[@]}" countdown/time-up.wav
ff -f lavfi -i "sine=f=1046.5:d=1.4" -f lavfi -i "sine=f=1318.5:d=1.4" -f lavfi -i "sine=f=1568:d=1.4" \
   -filter_complex "[1]adelay=60|60[b];[2]adelay=120|120[c];[0][b][c]amix=inputs=3:normalize=0,afade=t=in:d=0.005,afade=t=out:st=0.15:d=1.25:curve=exp,volume=0.35" "${OUT[@]}" answer-reveal/chime.wav
ff -f lavfi -i "anoisesrc=d=0.7:c=pink:a=0.5:seed=7" -af "highpass=f=300,lowpass=f=4000,afade=t=in:d=0.35:curve=qsin,afade=t=out:st=0.35:d=0.35:curve=qsin" "${OUT[@]}" transitions/whoosh.wav
ff -f lavfi -i "aevalsrc=0.6*sin(2*PI*(260+2600*t)*t)*exp(-28*t):d=0.18:s=48000" "${OUT[@]}" general/pop.wav
# Countdown ticks: a woody tick, a low tock and a clean digital blip (short, no clipping).
ff -f lavfi -i "aevalsrc=0.6*sin(2*PI*1250*t)*exp(-75*t)+0.24*sin(2*PI*2600*t)*exp(-120*t):d=0.12:s=48000" "${OUT[@]}" timer/tick-wood.wav
ff -f lavfi -i "aevalsrc=0.62*sin(2*PI*(430-120*t)*t)*exp(-34*t):d=0.18:s=48000" "${OUT[@]}" timer/tick-tock.wav
ff -f lavfi -i "sine=f=1500:d=0.06" -af "afade=t=in:d=0.003,afade=t=out:st=0.03:d=0.03,volume=6.5" "${OUT[@]}" timer/tick-blip.wav
ls -l timer countdown answer-reveal transitions general
