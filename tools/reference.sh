#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
mkdir -p reference
ffmpeg -loglevel error -y -i "${1:-$HOME/Downloads/spaces.mp4}" -frames:v 360 -vf 'scale=in_color_matrix=bt709:out_range=full,format=rgb24' -start_number 0 reference/%03d.png
