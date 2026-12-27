#!/usr/bin/env bash
# Restore Meshopt + reduce only unrigged surfaces in the Tripo exports.
set -euo pipefail
cd "$(dirname "$0")/../../.."
mkdir -p tmp/first-catch
for name in "$@"; do
  case "$name" in
    hand) ratio=0.112;;
    foot) ratio=0.098;;
    elf) ratio=0.375;;
    vessel) ratio=0.24;;
    *) exit 1;;
  esac
  web/node_modules/.bin/gltfpack -i "art/jar/source/$name.glb" -o "tmp/first-catch/$name.glb" -si "$ratio" -sp -sv -se 0.01 -noq -gt -v
done
