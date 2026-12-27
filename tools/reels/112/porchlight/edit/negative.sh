#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
T="$PWD/../../../../tmp/passage/porch"
mkdir -p "$T"
for i in grade/develop edit/conform; do
  clang++ -std=c++17 -O3 -fobjc-arc -framework Foundation -framework Metal -framework MetalPerformanceShaders "$i.mm" -o "$T/${i##*/}"
done
for i in 1 2 3 4 5 6; do
  ffmpeg -loglevel error -i "shots/shot0$i-1.mp4" -an -vf "scale=768:1344:in_color_matrix=bt709:out_range=full:flags=spline+accurate_rnd" -pix_fmt rgba -f rawvideo -
done | "$T/conform" edit/conform.metal | "$T/develop" grade/develop.metal 768 1344 0 -.24 23 1 0 | \
ffmpeg -loglevel error -f rawvideo -pix_fmt rgba -s 768x1344 -r 24 -i - -filter:v "crop=756:1344:6:0,scale=1080:1920:flags=lanczos+accurate_rnd:out_color_matrix=bt709:out_range=tv,setsar=1" -an -color_range tv -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:v libx264 -crf 11 -threads 8 -preset fast -pix_fmt yuv444p -movflags +faststart -y "$T/graded.mp4"
ffprobe -v error -show_entries stream=nb_frames,width,height,duration -of compact "$T/graded.mp4"
