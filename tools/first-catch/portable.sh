#!/bin/bash
# Package the self-contained web build and verify the copy a player receives.
set -euo pipefail
cd "$(dirname "$0")/../.."
root="$PWD/output/first-catch"
file="$root/First Catch - Play.zip"
mkdir -p tmp/first-catch
check=$(mktemp -d "$PWD/tmp/first-catch/web.XXXXXXXX")
trap 'rm -rf -- "$check"' EXIT
test -s "$root/Anemoia.html"
zip -Xjq "$check/play.zip" "$root/Anemoia.html" 'tools/first-catch/Start here.txt'
unzip -q "$check/play.zip" -d "$check/play"
cmp "$root/Anemoia.html" "$check/play/Anemoia.html"
GROVE_URL="file://$check/play/Anemoia.html" node web/tools/first-catch/play.mjs
mv "$check/play.zip" "$file"
md5 "$file"
