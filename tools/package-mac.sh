#!/bin/bash
# The game embeds its own world snapshot. Studio reads the editable project.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(awk -F'"' '/^version = /{print $2; exit}' Cargo.toml)
mkdir -p target/icons
swift tools/icons.swift target/icons

package_app() {
  local name="$1" suffix="$2" symbol="$3" bundle
  bundle="$PWD/target/$name.app"
  mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
  cp target/release/anemoia "$bundle/Contents/MacOS/$name.new"
  mv "$bundle/Contents/MacOS/$name.new" "$bundle/Contents/MacOS/$name"
  iconutil -c icns "target/icons/$symbol.iconset" -o "$bundle/Contents/Resources/AppIcon.icns"
  if [ "$symbol" = Game ]; then
    rsync -a --delete --exclude='.DS_Store' assets/ "$bundle/Contents/Resources/assets/"
    ln -sfn ../Resources/assets "$bundle/Contents/MacOS/assets"
  fi
  cat > "$bundle/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
<key>CFBundleExecutable</key><string>$name</string>
<key>CFBundleIdentifier</key><string>local.anemoia.$suffix</string>
<key>CFBundleName</key><string>$name</string>
<key>CFBundleIconFile</key><string>AppIcon</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>$version</string>
<key>CFBundleVersion</key><string>2</string>
<key>NSHighResolutionCapable</key><true/>
</dict>
</plist>
PLIST
  plutil -lint "$bundle/Contents/Info.plist"
  codesign --force --sign - "$bundle"
  codesign --verify --strict "$bundle"
  (cd / && env -u ANEMOIA_ASSETS "$bundle/Contents/MacOS/$name" --validate-world)
}

cargo build --release --locked --features editor
package_app "Anemoia Studio" studio Studio
cargo build --release --locked
package_app Anemoia grove Game
