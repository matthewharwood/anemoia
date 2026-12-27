#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
T="$PWD/../../../../tmp/passage/porch"
mkdir -p references "$T"
if [[ ! -f "$T/graded.mp4" ]]; then bash edit/negative.sh; fi
if [[ ! -f edit/master.wav ]]; then bash edit/master.sh; fi
if [[ "${HUD:-1}" == 1 ]]; then
  node edit/hud.cjs | ffmpeg -loglevel error -framerate 24 -vcodec png -f image2pipe -i - -c:v qtrle -pix_fmt argb -y "$T/controls.mov"
fi
options=(-map_metadata -1 -metadata artist=Anemoia -c:v libx264 -preset slow -crf 15.8 -profile:v high -level 4.1 -g 48 -bf 3 -pix_fmt yuv420p -threads 10 -colorspace bt709 -color_trc bt709 -color_primaries bt709 -color_range tv -c:a aac -b:a 256k -ar 48000 -ac 2 -c:s mov_text -metadata:s:s:0 language=eng -metadata:s:s:0 handler_name="English" -disposition:s:0 0 -movflags +faststart -t 30 -y)
ffmpeg -loglevel error -i "$T/graded.mp4" -i "$T/controls.mov" -i edit/master.wav -i Anemoia-Porchlight.en.srt -filter_complex "[1:v]scale=1080:1920:out_color_matrix=bt709:out_range=tv,format=yuva444p[ink];[0:v][ink]overlay=format=yuv444:alpha=straight:shortest=1,format=yuv420p[print]" -map "[print]" -map 2:a -map 3:s "${options[@]}" -metadata title="Anemoia  /  Porchlight" Anemoia-Porchlight.mp4
if [[ "${CLEAN:-1}" == 1 ]]; then
  ffmpeg -loglevel error -i "$T/graded.mp4" -i edit/master.wav -i Anemoia-Porchlight.en.srt -map 0:v -map 1:a -map 2:s "${options[@]}" -metadata title="Anemoia  /  Porchlight  /  Clean" references/Porchlight-Clean.mp4
fi
ffprobe -v error -show_entries stream=codec_name,width,height,r_frame_rate,duration,nb_frames:format=duration,size -of compact Anemoia-Porchlight.mp4
