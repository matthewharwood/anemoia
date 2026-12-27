#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
ffmpeg -nostdin -n -loglevel error -i h3-original.mp4 \
  -i ../../../../assets/sounds/window.ogg \
  -i ../../../../atlas/sound/3.mp3 -i ../../../../atlas/sound/6.mp3 -i ../../../../atlas/sound/8.mp3 \
  -filter_complex '[0:a]aresample=48000,highpass=f=38,acompressor=threshold=0.11:ratio=3.5:attack=3:release=120,volume=7dB[walk];
[1:a]asetrate=30200,aresample=48000,lowpass=f=230,highpass=f=33,afade=t=in:d=0.35,afade=t=out:st=3.55:d=2.8,atrim=end=6.5,volume=-4dB,pan=stereo|c0=c0|c1=0.9*c0[weight];
[2:a]atrim=start=0.02:end=2.87,asetpts=PTS-STARTPTS,asetrate=38000,aresample=48000,afade=t=in:d=0.12,afade=t=out:st=1.1:d=1.4,volume=0dB,adelay=5040:all=1[seal];
[2:a]atrim=end=2.82,asetpts=PTS-STARTPTS,asetrate=35500,aresample=48000,afade=t=in:d=0.074,afade=t=out:st=2.75:d=0.7,volume=6dB,adelay=8290:all=1[water];
[2:a]atrim=start=2.85:end=4.98,asetpts=PTS-STARTPTS,asetrate=37000,aresample=48000,afade=t=in:d=0.56,afade=t=out:st=1.45:d=0.95,volume=-11dB,adelay=9120:all=1[wave];
[3:a]aresample=48000,afade=t=in:d=0.2,afade=t=out:st=2.1:d=1.6,volume=0dB,adelay=10560:all=1[drops];
[4:a]aresample=48000,afade=t=in:d=1.4,afade=t=out:st=4.65:d=0.3,volume=-4dB,adelay=10020:all=1[trees];
[walk][weight][seal][water][wave][drops][trees]amix=inputs=7:duration=first:normalize=0,volume=2.0dB,alimiter=limit=0.78:attack=5:release=125:level=0:latency=1,afade=t=in:d=0.04,afade=t=out:st=14.72:d=0.28,atrim=end=15[mix]' \
  -map 0:v:0 -map '[mix]' -vf 'crop=756:1344:6:0,scale=1080:1920:flags=lanczos,setsar=1,format=yuv420p' \
  -c:v libx264 -profile:v high -preset slow -crf 16 -maxrate 16M -bufsize 32M \
  -c:a aac -b:a 192k -ar 48000 -ac 2 -movflags +faststart -t 15 \
  -metadata title="Anemoia — The House That Walks" 'Anemoia-The-House-That-Walks.mp4'
