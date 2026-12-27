#!/bin/bash
# Run once from anywhere to export the approved H3 take. Keep the raw film unchanged.
set -euo pipefail
cd "$(dirname "$0")"
snd=../../../../../assets/sounds
atlas=../../../../../atlas/sound
# H3 cuts to the new angle on frame 286. Extend that reaction before speech.
# The input's spoken ending is outside both trims. Leave the footsteps in sync.
ffmpeg -nostdin -n -v error -i h3-original.mp4 -i "$snd/window.ogg" -i "$atlas/3.mp3" -i "$atlas/6.mp3" -i "$snd/canopy.ogg" -i "$snd/bird.ogg" -i "$snd/room1.ogg" -i "$snd/room2.ogg" \
  -filter_complex '[0:v]split=2[grove][look];
[grove]trim=end_frame=286,setpts=PTS-STARTPTS[wide];
[look]trim=start_frame=286:end_frame=330,setpts=1.72*(PTS-STARTPTS),tpad=stop=3:stop_mode=clone,minterpolate=fps=24:mi_mode=mci:mc_mode=aobmc:me_mode=bidir:me=epzs:search_param=16:mb_size=8:vsbmc=1,trim=end_frame=74,setpts=N/(24*TB)[close];
[wide][close]concat=n=2:v=1:a=0,fps=24,crop=756:1344:6:0,scale=1080:1920:flags=lanczos,setsar=1,format=yuv420p[picture];
[0:a]atrim=end=13.50,aresample=48000,highpass=f=55,treble=g=-4:f=5400,acompressor=threshold=0.085:ratio=4:attack=2:release=90,afade=t=out:st=13.10:d=0.37,volume=4.5dB,apad=whole_dur=15[walk];
[1:a]asetrate=31500,aresample=48000,lowpass=f=230,highpass=f=38,afade=t=in:d=0.75,afade=t=out:st=3.7:d=2.4,atrim=end=6.15,volume=-4dB,pan=stereo|c0=c0|c1=0.90*c0[weight];
[2:a]atrim=start=0.02:end=2.75,asetpts=PTS-STARTPTS,asetrate=34000,aresample=48000,afade=t=in:d=0.12,afade=t=out:st=1.9:d=1.4,volume=3dB,adelay=3220:all=1[seal];
[2:a]atrim=end=2.75,asetpts=PTS-STARTPTS,asetrate=38800,aresample=48000,afade=t=in:d=0.07,afade=t=out:st=1.65:d=1.3,volume=6dB,adelay=8280:all=1[water];
[2:a]atrim=start=2.85:end=4.98,asetpts=PTS-STARTPTS,asetrate=38000,aresample=48000,afade=t=in:d=0.56,afade=t=out:st=1.4:d=0.97,volume=-11dB,adelay=8530:all=1[wave];
[3:a]aresample=48000,afade=t=in:d=0.2,afade=t=out:st=2.1:d=1.6,volume=0dB,adelay=9870:all=1[drops];
[4:a]atrim=start=0.32,asetpts=PTS-STARTPTS,aresample=48000,afade=t=in:d=1.06,afade=t=out:st=3.80:d=0.55,volume=-8dB,adelay=10650:all=1[trees];
[5:a]asetrate=38000,aresample=48000,lowpass=f=4700,volume=-17dB,adelay=13235:all=1[call];
[6:a]asetrate=39500,aresample=48000,volume=-7dB,adelay=10090:all=1[step1];
[7:a]aresample=48000,volume=-7dB,adelay=10680:all=1[step2];
[walk][weight][seal][water][wave][drops][trees][call][step1][step2]amix=inputs=10:duration=first:normalize=0,volume=2.5dB,alimiter=limit=0.79:attack=5:release=120:level=0:latency=1,afade=t=in:d=0.04,afade=t=out:st=14.64:d=0.36,atrim=end=15[mix]' \
  -map '[picture]' -map '[mix]' -c:v libx264 -profile:v high -crf 16 -preset slow \
  -maxrate 18M -bufsize 36M -c:a aac -b:a 192k -ar 48000 -ac 2 \
  -movflags +faststart -t 15 -metadata title="Anemoia — The Door and the Window" \
  'Anemoia-The-Door-and-the-Window.mp4'
