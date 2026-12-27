#!/bin/bash
# Rebuild the local cut of Last Stop from the moving Lilac Mist take.
set -euo pipefail
cd "$(dirname "$0")"
snd=../../../../../assets/sounds
atlas=../../../../../atlas/sound
root=../../../../..
work=$(mktemp -d "${TMPDIR:-/tmp}/last-stop-rebuild.XXXXXX")
trap 'rm -rf "$work"' EXIT
if [ -n "${VIDEO_MASKS:-}" ]; then
    matte="$VIDEO_MASKS"
else
    mkdir -p "$work/stills" "$work/masks"
    ffmpeg -nostdin -loglevel error -i ../lilac-mist/h3-original.mp4 -vf "select='between(n,302,359)'" -fps_mode passthrough -start_number 302 "$work/stills/%03d.png"
    swift Foreground.swift person 302 359 "$work/masks" "$work/stills"
    matte="$work/masks"
fi
"$root/.venv/bin/python" cut.py "$matte" | \
ffmpeg -nostdin -n -v error -i ../lilac-mist/h3-original.mp4 \
  -i "$snd/window.ogg" -i "$atlas/3.mp3" -i "$atlas/6.mp3" -i "$snd/canopy.ogg" \
  -i "$snd/room1.ogg" -i "$snd/room2.ogg" -i "$snd/step1.ogg" -i "$snd/step2.ogg" -i "$atlas/4.mp3" \
  -i "$atlas/5.mp3" -i "$snd/bird.ogg" -i "$snd/room0.ogg" -i "$snd/room3.ogg" \
  -f rawvideo -pixel_format bgr24 -video_size 756x1344 -framerate 24 -i pipe:0 \
  -f lavfi -i 'aevalsrc=0.07*sin(2*PI*1063*t)*exp(-3.7*t)+0.045*sin(2*PI*1689*t)*exp(-5.9*t)+0.012*sin(2*PI*2535*t)*exp(-8*t):s=48000:d=1.55' \
  -filter_complex '[14:v]scale=1080:1920:flags=lanczos,setsar=1,format=yuv420p[picture];
[0:a]aresample=48000,highpass=f=68,lowpass=f=7900,treble=g=-7:f=4200,acompressor=threshold=0.055:ratio=4.5:attack=2:release=110:detection=peak,volume=-4.5dB,afade=t=out:st=11.32:d=1.2,atrim=end=15[walk];
[1:a]asetrate=32000,aresample=48000,lowpass=f=390,highpass=f=39,afade=t=in:d=0.55,afade=t=out:st=3.15:d=1.58,atrim=end=4.8,volume=-3dB,pan=stereo|c0=c0|c1=0.94*c0[weight];
[2:a]atrim=start=0.025:end=2.55,asetpts=PTS-STARTPTS,asetrate=37500,aresample=48000,afade=t=in:d=0.13,afade=t=out:st=1.29:d=1.42,volume=0dB,adelay=2690:all=1[opening];
[2:a]atrim=end=2.95,asetrate=37400,aresample=48000,afade=t=in:d=0.19,afade=t=out:st=2.05:d=1.32,volume=4dB,adelay=5720:all=1[water];
[3:a]aresample=48000,afade=t=in:d=0.23,afade=t=out:st=2.1:d=1.8,volume=1dB,adelay=6960:all=1[drops];
[4:a]asetrate=39500,aresample=48000,afade=t=in:d=1.02,afade=t=out:st=4.86:d=0.47,lowpass=f=6200,volume=-10dB,adelay=9660:all=1[grove];
[5:a]asetrate=38000,aresample=48000,pan=stereo|c0=c0|c1=0.7*c0,adelay=7770:all=1[wood1];
[6:a]aresample=48000,volume=-4dB,pan=stereo|c0=0.7*c0|c1=c0,adelay=8130:all=1[wood2];
[7:a]aresample=48000,lowpass=f=3700,volume=-13dB,adelay=11650:all=1[foot1];
[8:a]aresample=48000,lowpass=f=3500,volume=-14dB,adelay=12210:all=1[foot2];
[9:a]aresample=48000,afade=t=in:d=1.3,afade=t=out:st=4.53:d=0.42,volume=1dB,adelay=10000:all=1[leaves];
[10:a]atrim=end=2.95,asetrate=37700,aresample=48000,lowpass=f=3400,afade=t=in:d=0.17,afade=t=out:st=2.88:d=0.55,volume=2dB,adelay=2490:all=1[hinge];
[2:a]atrim=start=2.82:end=4.96,asetpts=PTS-STARTPTS,asetrate=39400,aresample=48000,afade=t=in:d=0.42,afade=t=out:st=1.46:d=0.89,volume=-8dB,adelay=6080:all=1[ripple];
[11:a]asetrate=36200,aresample=48000,lowpass=f=4200,volume=-19dB,adelay=13020:all=1[bird];
[12:a]asetrate=39000,aresample=48000,pan=stereo|c0=c0|c1=0.68*c0,volume=-2dB,adelay=8580:all=1[wood3];
[13:a]aresample=48000,pan=stereo|c0=0.72*c0|c1=c0,volume=1dB,adelay=9000:all=1[wood4];
[9:a]asetrate=36000,aresample=48000,afade=t=in:d=0.55,afade=t=out:st=4.1:d=1.9,volume=0dB[woods];
[15:a]afade=t=in:d=0.003,afade=t=out:st=1.3:d=0.22,aecho=0.86:0.75:90|184:0.22|0.11,pan=stereo|c0=c0|c1=.88*c0,adelay=2540:all=1[bell];
[walk][weight][opening][water][drops][grove][wood1][wood2][foot1][foot2][leaves][hinge][ripple][bird][wood3][wood4][woods][bell]amix=inputs=18:duration=first:normalize=0,volume=8dB,alimiter=limit=0.78:attack=5:release=105:level=0:latency=1,afade=t=in:d=0.04,afade=t=out:st=14.66:d=0.34,atrim=end=15[mix]' \
  -map '[picture]' -map '[mix]' -c:v libx264 -profile:v high -preset slow -crf 16 -maxrate 18M -bufsize 36M \
  -c:a aac -b:a 192k -ar 48000 -ac 2 -movflags +faststart -t 15 \
  -metadata title="Anemoia — Last Stop" 'Anemoia-Last-Stop.mp4'
