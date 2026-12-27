#!/bin/bash
# End-to-end acceptance checks on a disposable project copy. Keep the windows
# visible and focused for the keyboard and mouse loop. Run after package-mac.sh.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p captures
game="${APP:-$PWD/target/Anemoia.app/Contents/MacOS/Anemoia}"
studio="${STUDIO:-$PWD/target/Anemoia Studio.app/Contents/MacOS/Anemoia Studio}"
scratch=$(mktemp -d "${TMPDIR:-/tmp}/anemoia-check.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
export ANEMOIA_ASSETS="$scratch/assets"
cp -R assets "$scratch/"
touch "$ANEMOIA_ASSETS/.disposable"
cp tests/first-route.ron "$ANEMOIA_ASSETS/world.ron"
world="$ANEMOIA_ASSETS/world.ron"
save="$scratch/checkpoint.ron"
unset ANEMOIA_EXPECT_RECOVERY
run_check() {
  local log="captures/$1.log"
  shift
  if ! "$@" >"$log" 2>&1; then tail -40 "$log"; exit 1; fi
  if ! grep 'PASS ·' "$log" || grep -E 'ERROR|panicked|Validation Error|failed to load' "$log"; then
    tail -24 "$log"
    exit 1
  fi
}
if [[ "${1:-all}" = studio || "${1:-all}" = all ]]; then
  run_check studio env ANEMOIA_TEST_IMPORTS=1 "$studio" --editor-check
  grep -q 'PASS · imported' captures/studio.log
  grep -q 'PASS · intercepted' captures/studio.log
fi
if [[ "${1:-all}" = game || "${1:-all}" = all ]]; then
  "$game" --validate-world
  sed 's/scene:Grove,/scene:Glb("cards\/deliberately-missing.glb"),/' "$world" >"$scratch/broken.ron"
  if "$game" --validate-world --world "$scratch/broken.ron" >captures/invalid.log 2>&1; then exit 1; fi
  grep -q 'Missing cards/deliberately-missing.glb' captures/invalid.log
  ANEMOIA_EXPECT_RECOVERY=1 "$game" --exercise --world "$scratch/broken.ron" --save "$save" >captures/recovery.log 2>&1
  grep 'PASS · rejected' captures/recovery.log
  run_check resume1 env ANEMOIA_CYCLES=1 "$game" --exercise --save "$save"
  grep -q 'previous upper visits 0 · inventory Some' captures/resume1.log
  run_check resume2 env ANEMOIA_CYCLES=1 "$game" --exercise --save "$save"
  grep -q 'previous upper visits 2 · inventory Some' captures/resume2.log
  run_check walk "$game" --walk-route
  run_check cycles env ANEMOIA_CYCLES="${ANEMOIA_CYCLES:-3}" "$game" --exercise
fi
cmp tests/first-route.ron "$world"
