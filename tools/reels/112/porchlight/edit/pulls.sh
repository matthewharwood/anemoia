#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p references/film references/play
while read -r frame slug; do
  [ -n "$slug" ] || continue
  ffmpeg -nostdin -v error -i references/Porchlight-Clean.mp4 -vf "select='eq(n,$frame)'" -fps_mode passthrough -frames:v 1 -y "references/film/$slug.png"
done <<'KEYS'
0 000-arrival
43 043-venn
108 108-nella
124 124-on-loan
155 155-transfer
221 221-pockets
258 258-path
296 296-fern
345 345-folded
398 398-airborne
416 416-sweep
428 428-captive
450 450-dew
470 470-seal
537 537-porch
575 575-reach
608 608-receipt
637 637-release
672 672-recognition
716 716-kitchen
KEYS
for i in 121 181 221 273 340 395 451 530 589 696; do
  ffmpeg -nostdin -v error -i Anemoia-Porchlight.mp4 -vf "select='eq(n,$i)'" -fps_mode passthrough -frames:v 1 -y "references/play/$i.png"
done
