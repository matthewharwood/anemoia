#!/bin/bash
# Rebuild the 15-second stereo location mix. No picture processing.
set -euo pipefail
cd "$(dirname "$0")"
snd=../../../../../../assets/sounds
fx=../../../../../../atlas/sound

# Keep the upper rain texture continuous. Duck the native bass as the shell
# arrives, then restore its footfalls after the overloaded 5–7 second passage.
# Short spatial details are panned from the stair to either side of the path.
ffmpeg -nostdin -v error -y \
  -i h3-original.mp4 -i "$snd/canopy.ogg" -i "$fx/4.mp3" -i "$fx/3.mp3" \
  -i "$fx/6.mp3" -i "$snd/room1.ogg" -i "$snd/room2.ogg" -i "$snd/room3.ogg" \
  -i "$snd/step0.ogg" -i "$snd/step1.ogg" -i "$snd/step2.ogg" -i "$snd/step3.ogg" \
  -i "$snd/fern.ogg" -i "$fx/5.mp3" -i "$snd/leaves.ogg" \
  -filter_complex "
[0:a]aresample=48000,atrim=end_sample=720000,asplit=3[air][body][feet];
[air]highpass=f=1190,lowpass=f=10900,treble=f=5700:g=-2.5,volume='1.3-0.68*clip((t-4.85)/0.36,0,1)+0.68*clip((t-6.9)/0.5,0,1)':eval=frame[rain];
[body]highpass=f=143,lowpass=f=840,acompressor=threshold=0.032:ratio=3.5:attack=4:release=170,volume=-9dB,afade=t=in:d=0.38,afade=t=out:st=3.38:d=1.76:curve=hsin,atrim=end=5.15[glide];
[feet]highpass=f=105,lowpass=f=1300,acompressor=threshold=0.032:ratio=3.8:attack=2:release=110:detection=peak,afade=t=in:st=7.04:d=0.54:curve=hsin,volume=0.2dB[walk];
[1:a]asetrate=36800,aresample=48000,lowpass=f=7800,volume=-10dB,afade=t=out:st=3.19:d=2.4:curve=hsin[canopy];
[2:a]asetrate=35000,aresample=48000,highpass=f=120,lowpass=f=7900,afade=t=in:d=1.1,afade=t=out:st=4.65:d=1.56:curve=hsin,volume=2dB,adelay=2150:all=1[woods];
[14:a]asetrate=35100,aresample=48000,lowpass=f=5600,volume=-16dB,afade=t=in:d=1.4:curve=hsin,afade=t=out:st=3.22:d=1.81:curve=hsin,adelay=6200:all=1[brush];
[1:a]asetrate=42100,aresample=48000,lowpass=f=8200,afade=t=in:d=1.32:curve=hsin,volume=-10dB,adelay=10030:all=1[grove];
[2:a]aresample=48000,lowpass=f=8600,volume=1dB,afade=t=in:d=1.48,adelay=10000:all=1[leaves];
[12:a]asetrate=36000,aresample=48000,lowpass=f=5000,volume=-15dB,afade=t=out:st=0.96:d=0.75,adelay=780:all=1[frond];
[13:a]atrim=start=1.36:end=2.77,asetpts=PTS-STARTPTS,asetrate=35100,aresample=48000,highpass=f=100,lowpass=f=2650,afade=t=in:d=0.14,afade=t=out:st=1.17:d=0.54,volume=-9dB,adelay=3850:all=1[hinge];
[3:a]atrim=end=2.83,asetrate=40000,aresample=48000,highpass=f=120,lowpass=f=7800,afade=t=in:d=0.115,afade=t=out:st=2.29:d=0.79:curve=hsin,volume=0dB,adelay=4020:all=1[water];
[4:a]asetrate=40500,aresample=48000,highpass=f=150,lowpass=f=7550,afade=t=in:d=0.72,afade=t=out:st=4.08:d=1.3:curve=hsin,volume=1dB,adelay=2890:all=1[drops];
[5:a]asetrate=38700,aresample=48000,pan=stereo|c0=c0|c1=0.78*c0,volume=-4dB,adelay=7100:all=1[oak1];
[6:a]asetrate=43000,aresample=48000,pan=stereo|c0=0.74*c0|c1=c0,volume=-7dB,adelay=7470:all=1[oak2];
[7:a]asetrate=39000,aresample=48000,pan=stereo|c0=0.81*c0|c1=c0,volume=-5dB,adelay=8075:all=1[oak3];
[8:a]asetrate=39800,aresample=48000,lowpass=f=3300,volume=-11dB,pan=stereo|c0=c0|c1=0.81*c1,adelay=8780:all=1[moss1];
[9:a]asetrate=40400,aresample=48000,lowpass=f=4100,volume=-11dB,pan=stereo|c0=0.79*c0|c1=c1,adelay=9240:all=1[moss2];
[10:a]aresample=48000,lowpass=f=3500,volume=-10dB,pan=stereo|c0=c0|c1=0.77*c1,adelay=10085:all=1[moss3];
[11:a]asetrate=42200,aresample=48000,lowpass=f=4450,volume=-11dB,pan=stereo|c0=0.82*c0|c1=c1,adelay=11885:all=1[moss4];
[9:a]asetrate=37900,aresample=48000,lowpass=f=3200,volume=-12dB,pan=stereo|c0=c0|c1=0.76*c1,adelay=12230:all=1[moss5];
[8:a]asetrate=42100,aresample=48000,lowpass=f=3850,volume=-15dB,pan=stereo|c0=0.78*c0|c1=c1,adelay=12750:all=1[moss6];
[rain][glide][walk][canopy][woods][brush][grove][leaves][frond][hinge][water][drops][oak1][oak2][oak3][moss1][moss2][moss3][moss4][moss5][moss6]amix=inputs=21:duration=first:normalize=0,highpass=f=55,treble=f=6200:g=-2.1,volume=13.7dB,alimiter=limit=0.78:attack=5:release=110:level=0:latency=1,afade=t=in:d=0.034,afade=t=out:st=14.72:d=0.28:curve=hsin,atrim=end_sample=720000[final]" \
  -map '[final]' -vn -ar 48000 -ac 2 -c:a pcm_s24le -map_metadata -1 mix.wav
ffmpeg -hide_banner -nostdin -i mix.wav -af ebur128=peak=true -f null - 2>&1 | sed -n '/Summary:/,$p'
