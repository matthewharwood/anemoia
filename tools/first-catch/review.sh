#!/bin/bash
# Make a Drive-sized review without retiming a single frame or changing sound.
set -euo pipefail
cd "$(dirname "$0")/../.."
root="$PWD/output/reels/112/first-catch"
mkdir -p tmp/first-catch
if [[ $# == 0 ]];then set -- MacBook Portrait Bevy;fi
python="${PYTHON:-$PWD/.venv/bin/python}"
for format in "$@";do
  case "$format" in
    MacBook|Portrait|Bevy) ;;
    *) echo "Expected MacBook, Portrait or Bevy" >&2; exit 2 ;;
  esac
  stem="First Catch - $format"
  dest="$root/$stem.mp4"
  src="$root/Anemoia - $stem.mp4"
  test -s "$src"
  if [[ -e "$dest" ]];then
    receipt="$root/checks/$stem.json"
    [[ -s "$receipt" && "$(md5 -q "$dest")" = "$(jq -r .md5 "$receipt")" ]] || {
      echo "Existing review differs from its receipt. Check $dest before replacing." >&2
      exit 1
    }
  fi
  tmp=$(mktemp -d "$PWD/tmp/first-catch/encode.XXXXXXXX")
  opts=(-hide_banner -nostdin -loglevel error -i "$src" -map 0:v:0 -c:v libx264
    -preset medium -threads 9 -b:v 8200k -g 120 -pix_fmt yuv420p
    -colorspace bt709 -color_trc iec61966-2-1 -color_primaries bt709 -passlogfile "$tmp/film")
  printf '%s   %s\n' "$(date -u)" "$stem"
  ffmpeg -y "${opts[@]}" -pass 1 -an -f null /dev/null
  ffmpeg -n "${opts[@]}" -pass 2 -map 0:a:0 -c:a copy -movflags +faststart+write_colr \
    -metadata title='Anemoia · First Catch' "$tmp/$stem.mp4"
  test "$(stat -f %z "$tmp/$stem.mp4")" -lt 103500000
  "$python" tools/first-catch/inspect_film.py "$tmp/$stem.mp4"
  mv "$tmp/$stem.mp4" "$dest"
  rm -- "$tmp/film-0.log" "$tmp/film-0.log.mbtree"
  rmdir "$tmp"
done
