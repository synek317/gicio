#!/usr/bin/env bash
# Wraps a gicio binary in an app bundle with its own identifier, for recording demos.
#
#   demo/record/app-bundle.sh BINARY [OUT_DIR]
#
# The bundle (OUT_DIR/gicio.app, OUT_DIR defaults to $TMPDIR/gicio-record) runs next to an
# installed gicio, and tools that control apps by bundle identifier find it as dev.gicio.record.
set -euo pipefail

bin=${1:?usage: app-bundle.sh BINARY [OUT_DIR]}
out=${2:-${TMPDIR:-/tmp}/gicio-record}
here=$(cd "$(dirname "$0")" && pwd)
app="$out/gicio.app"

rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin" "$app/Contents/MacOS/gicio"
cp "$here/../../src-tauri/icons/icon.icns" "$app/Contents/Resources/icon.icns"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleIdentifier</key><string>dev.gicio.record</string>
  <key>CFBundleName</key><string>gicio</string>
  <key>CFBundleExecutable</key><string>gicio</string>
  <key>CFBundleIconFile</key><string>icon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
echo "$app"
