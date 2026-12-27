#!/bin/bash
# A separate, relocatable Apple silicon build of the lesson. This bundle
# starts on the Grove card and does not load or save a campaign.
set -euo pipefail
cd "$(dirname "$0")/../.."
name="Anemoia - First Catch"
base="$PWD/output/first-catch"
mkdir -p "$base" target/icons tmp/first-catch
cargo build --release --locked
if [[ ! -d target/icons/Game.iconset ]];then swift tools/icons.swift target/icons;fi
work=$(mktemp -d "$PWD/tmp/first-catch/package.XXXXXXXX")
app="$work/$name.app"
bundle="$app/Contents"
mkdir -p "$bundle/MacOS" "$bundle/Resources"
cp target/release/anemoia "$bundle/MacOS/$name"
rsync -a --exclude='.DS_Store' assets/ "$bundle/Resources/assets/"
ln -s ../Resources/assets "$bundle/MacOS/assets"
iconutil -c icns target/icons/Game.iconset -o "$bundle/Resources/AppIcon.icns"
cat > "$bundle/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>$name</string>
<key>CFBundleName</key><string>$name</string>
<key>CFBundleIdentifier</key><string>local.anemoia.first-catch</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleIconFile</key><string>AppIcon</string>
<key>CFBundleShortVersionString</key><string>0.1.0</string>
<key>CFBundleVersion</key><string>3</string>
<key>NSHighResolutionCapable</key><true/>
<key>NSSupportsAutomaticGraphicsSwitching</key><true/>
</dict></plist>
PLIST
plutil -lint "$bundle/Info.plist"
codesign --sign - "$app"
codesign --verify --strict "$app"
(cd / && env -u ANEMOIA_ASSETS "$bundle/MacOS/$name" --validate-world)
if [[ -e "$base/$name.app" ]];then
  mv "$base/$name.app" "$work/prior.app"
fi
mv "$app" "$base/$name.app"
echo "$base/$name.app"
