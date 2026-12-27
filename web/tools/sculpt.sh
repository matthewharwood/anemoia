#!/bin/bash
# Reduce the private Tripo originals to a staging mesh. Don't decimate the rig.
set -euo pipefail
web="$(cd "$(dirname "$0")/.." && pwd)"
work="$web/../tmp/passage/geo"
mkdir -p "$work"
for name in "$@"; do
 case "$name" in
  Venn|Nella) ratio=0.0235;;
  LastStop) ratio=0.0315;;
  *) exit 2;;
 esac
 "$web/node_modules/.bin/gltfpack" -i "${SCULPTS:-$HOME/Downloads}/Anemoia-$name-source.glb" -o "$work/$name.glb" -si "$ratio" -sp -sv -se 0.025 -noq -gt -v
done
