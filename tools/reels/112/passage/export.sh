#!/bin/bash
# Usage: bash export.sh <scratch> [output.mp4]
set -euo pipefail
cd "$(dirname "$0")"
python=../../../../.venv/bin/python
test -s sound.wav || bash sound.sh
"$python" composite.py "$1" | ffmpeg -nostdin -hide_banner -v error -n \
  -f rawvideo -pixel_format bgr24 -video_size 720x1280 -framerate 24 -i pipe:0 -i sound.wav \
  -map 0:v:0 -map 1:a:0 -vf 'scale=1080:1920:flags=lanczos:out_color_matrix=bt709:out_range=tv,setsar=1,format=yuv420p' \
  -color_primaries bt709 -colorspace bt709 -color_trc bt709 -color_range tv \
  -c:v libx264 -profile:v high -crf 15 -maxrate 23M -bufsize 36M -preset medium -threads 10 \
  -c:a aac -b:a 240k -ar 48000 -ac 2 -t 45 -movflags +faststart \
  -metadata title="Anemoia — Through the Grove" "${2:-Anemoia-Through-the-Grove.mp4}"
"$python" ../threshold/last-stop/one-take/check-continuity.py "${2:-Anemoia-Through-the-Grove.mp4}" | tee continuity.json
