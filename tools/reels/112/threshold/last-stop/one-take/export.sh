#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/anemoia-arrival.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
clang++ -std=c++17 -O3 -dynamiclib projection.cpp -o "$tmp/project.dylib"
test -f mix.wav || bash mix.sh
../../../../../../.venv/bin/python approach.py "$tmp/project.dylib" | \
  ffmpeg -nostdin -n -v error -f rawvideo -pixel_format bgr24 -video_size 768x1344 -framerate 24 -i pipe:0 -i mix.wav \
    -map 0:v:0 -map 1:a:0 -vf 'scale=1080:1920:flags=lanczos,setsar=1,format=yuv420p' \
    -c:v libx264 -profile:v high -preset slow -crf 15 -maxrate 18M -bufsize 36M -c:a aac -b:a 192k -ar 48000 -ac 2 \
    -t 15 -movflags +faststart -metadata title="Anemoia — Last Stop · One Take" "${1:-Anemoia-Last-Stop-One-Take.mp4}"
