#!/bin/bash
# Create a fresh isolated render of the whole passage on this Mac.
# All builds, game captures and Vision mats go into a new temporary directory.
set -euo pipefail
cd "$(dirname "$0")"
here="$PWD"
root="$(cd ../../../.. && pwd)"
py="$root/.venv/bin/python"
take="$here/../threshold/last-stop/one-take/Anemoia-Last-Stop-One-Take.mp4"
out=${1:-Anemoia-Through-the-Grove.mp4}
if test -e "$out"; then echo "Choose a new MP4 file name to keep the existing export." >&2; exit 1; fi
work=$(mktemp -d /tmp/anemoia-grove-film.XXXXXX)
echo "Scratch directory $work"
"$py" prepare.py "$work"
(
  cd "$work"
  CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64 cargo build --release --locked --offline -j 11
  export ANEMOIA_ASSETS="$work/assets"
  target/release/anemoia --bake-grove
  START=336 STEP=1 COUNT=744 target/release/anemoia --movie
  mkdir depth
  cd depth
  cp ../path.csv .
  cp ../assets/shaders/depth.wgsl ../assets/shaders/air.wgsl
  ANEMOIA_NEUTRAL=1 DEPTH=1 START=580 STEP=1 COUNT=500 ../target/release/anemoia --movie
)
mkdir -p "$work/frames"
ffmpeg -nostdin -v error -i "$take" -vf scale=768:1344 -fps_mode passthrough -start_number 0 "$work/frames/%03d.png"
swiftc -O Subjects.swift -o "$work/extract"
"$work/extract" "$work/frames" "$work/people" people $(seq 200 359)
"$work/extract" "$work/frames" "$work/masks" all $(seq 124 359)
"$py" layers.py "$work"
"$py" surface.py "$work"
bash sound.sh
bash export.sh "$work" "$out"
