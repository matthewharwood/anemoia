#!/bin/bash
# Capture the actual renderer at regular simulation intervals.
set -eu
cd "$(dirname "$0")/.."
mkdir -p captures
if [ "$#" -eq 0 ]; then set -- proof movie tour bench panel; fi
for mode in "$@"; do
  log="captures/$mode.log"
  if [ -n "${APP:-}" ]; then
    "$APP" "--$mode" > "$log" 2>&1
  else
    cargo run --locked --release -- "--$mode" > "$log" 2>&1
  fi
  if grep -E 'ERROR|panicked|Validation Error|failed to load' "$log"; then cat "$log"; exit 1; fi
  grep -E 'RENDER|PANEL|BENCH' "$log"
done
