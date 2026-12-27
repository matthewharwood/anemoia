#!/bin/bash
set -eu -o pipefail
cd "$(dirname "$0")"
T="$PWD/../../../../../tmp/passage/porch"
for item in 01-loan 03-wait 06-porchlight; do
  ffmpeg -v error -i "../boards/$item.png" -vf scale=243:432 -f rawvideo -pix_fmt rgba -y "$T/one.rgba"
  cp "$T/one.rgba" "$T/grid.rgba"
  for settings in "-39.5 1 0 0 1" "0 1 0 0 1" "0 0.24 23 1 0"; do
     "$T/develop" develop.metal 243 432 $settings < "$T/one.rgba" >> "$T/grid.rgba"
  done
  ffmpeg -v error -f rawvideo -pix_fmt rgba -s 243x432 -i "$T/grid.rgba" -vf 'tile=4x1' -y -frames:v 1 "$T/$item-grade.png"
done
ffmpeg -v error -i "$T/01-loan-grade.png" -i "$T/03-wait-grade.png" -i "$T/06-porchlight-grade.png" -filter_complex vstack=inputs=3 -frames:v 1 -y "$T/lookup.png"
