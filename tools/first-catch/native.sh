#!/bin/bash
# Uncut offscreen readback. The 48 kHz stereo mix comes from the exact same
# 120 Hz gameplay route in the web build. No image is taken from that master.
set -euo pipefail
cd "$(dirname "$0")/../.."
root="$PWD/output/reels/112/first-catch"
audio="${1:-$root/Anemoia - First Catch - MacBook.mp4}"
out="${2:-$root/Anemoia - First Catch - Bevy.mp4}"
[[ -s "$audio" && ! -e "$out" ]] || { echo "Supply the gameplay audio master and a new destination." >&2; exit 1; }
mkdir -p tmp/first-catch "$(dirname "$out")"
temp=$(mktemp -d "$PWD/tmp/first-catch/record.XXXXXXXX")
cargo build --release --locked
target/release/anemoia --first-catch-film "$temp/native.mp4"
n=$(ffprobe -v error -select_streams v:0 -show_entries stream=nb_frames -of csv=p=0 "$temp/native.mp4")
test "$n" = 5640
ffmpeg -hide_banner -loglevel error -nostdin -n -i "$temp/native.mp4" -i "$audio" -map 0:v:0 -map 1:a:0 -c copy \
  -bsf:v h264_metadata=colour_primaries=1:transfer_characteristics=13:matrix_coefficients=1 \
  -colorspace bt709 -color_primaries bt709 -color_trc iec61966-2-1 \
  -metadata title='Anemoia · First Catch' -metadata comment='Grove 112 / Bevy / one continuous camera' -movflags +faststart+write_colr -t 94 "$out"
ffprobe -v error -show_entries stream=width,height,nb_frames,codec_name:format=duration,size -of compact "$out"
rm -- "$temp/native.mp4"
rmdir "$temp"
