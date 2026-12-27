#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
T="$PWD/../../../../tmp/passage/porch"
../../../../.venv/bin/python edit/mix.py
ffmpeg -v error -i "$T/premix.wav" -af "aresample=192000,volume=6.95dB,alimiter=limit=0.804:attack=5:release=75:level=0:latency=1,aresample=48000,apad=whole_len=1440000,atrim=end_sample=1440000" -c:a pcm_s24le -y edit/master.wav
ffmpeg -hide_banner -i edit/master.wav -af ebur128=peak=true -f null - 2>&1 | tail -14
