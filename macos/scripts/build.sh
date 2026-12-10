#!/bin/sh
# Builds the Rust core and the Mac shell, then wraps the binary in a minimal
# app bundle (macos/build/Happy Telex.app) so macOS can grant it Accessibility.
# Signed ad hoc: after each rebuild, macOS may ask for the permission again
# (remove the old entry in Privacy & Security > Accessibility and add the new
# app). Proper signing and packaging are P2-04.
set -eu
# Keep in step with AppIdentity.bundleID (a unit test checks).
here="$(cd "$(dirname "$0")/.." && pwd)"
root="$(cd "$here/.." && pwd)"

cargo build --release --manifest-path "$root/Cargo.toml" -p happy_telex_core
swift build -c release --package-path "$here"

app="$here/build/Happy Telex.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$(swift build -c release --package-path "$here" --show-bin-path)/HappyTelex" "$app/Contents/MacOS/HappyTelex"
cp "$here/Resources/MenuBarIcon.pdf" "$here/Resources/AppIcon.icns" "$app/Contents/Resources/"
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>dev.gethappy.happytelex</string>
  <key>CFBundleName</key><string>Happy Telex</string>
  <key>CFBundleExecutable</key><string>HappyTelex</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>1</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>LSUIElement</key><true/>
</dict>
</plist>
PLIST
codesign --force --sign - "$app"
echo "Built: $app"
