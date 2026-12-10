#!/bin/bash
# Regenerates the Happy Telex icon files from the SVG artwork in assets/logo/.
#
# REQUIRES macOS: AppIcon.icns is built with `iconutil`, and the SVGs are rendered
# with AppKit through `swift` (tools/icons/render_svg.swift). Nothing else needs
# installing (no rsvg-convert). Renderer: NSImage draws each SVG at the exact pixel
# size, so every size is rendered from the vector source, not resampled.
#
# Inputs:  assets/logo/Mark_MonoSky.svg      (menu bar mark)
#          assets/logo/Favicon_SkyOnWhite.svg (app icon: blue mark on white)
# Outputs: macos/Resources/MenuBarIcon.png      18 px  (template, black + alpha)
#          macos/Resources/MenuBarIcon@2x.png   36 px  (template, black + alpha)
#          macos/Resources/MenuBarIcon.pdf      vector template
#          macos/Resources/AppIcon.icns         16 to 1024 px, 1x and 2x
#          a menu bar preview PNG in the temp folder (to look at, not committed)
#
# The menu bar mark's stroke is thickened from 14 to 22 units (of 200) so the
# strokes stay legible at 18 px. The original stroke renders at about 1.3 px and
# the horizontal bars come out grey. The thickened copy is made in a temp folder;
# the source SVG is not changed.
#
# Usage: tools/icons/build_icons.sh   (run from anywhere; needs ImageMagick `magick`
# for the preview only)

set -euo pipefail

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "build_icons.sh needs macOS (iconutil and AppKit)." >&2
  exit 1
fi

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
LOGO="$ROOT/assets/logo"
OUT="$ROOT/macos/Resources"
RENDER="$ROOT/tools/icons/render_svg.swift"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/happy-telex-icons.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

PREVIEW="${TMPDIR:-/tmp}/happy-telex-menubar_preview.png"

# 1. Menu bar mark: thicker stroke, pure black (template image).
# The swaps below are plain text substitutions; stop if the source no longer
# matches them, instead of silently producing a thin or coloured icon.
for needle in 'stroke-width="14"' '#0A6EBD'; do
  if ! grep -q "$needle" "$LOGO/Mark_MonoSky.svg"; then
    echo "Mark_MonoSky.svg no longer contains $needle; update build_icons.sh." >&2
    exit 1
  fi
done
sed -e 's/stroke-width="14"/stroke-width="22"/' \
    -e 's/#0A6EBD/#000000/' \
    "$LOGO/Mark_MonoSky.svg" > "$WORK/menubar_black.svg"
sed -e 's/stroke-width="14"/stroke-width="22"/' \
    -e 's/#0A6EBD/#FFFFFF/' \
    "$LOGO/Mark_MonoSky.svg" > "$WORK/menubar_white.svg"

swift "$RENDER" png "$WORK/menubar_black.svg" black \
  "$OUT/MenuBarIcon.png:18" "$OUT/MenuBarIcon@2x.png:36"

swift "$RENDER" pdf "$WORK/menubar_black.svg" "$OUT/MenuBarIcon.pdf" 18

# 2. App icon: every size rendered from the SVG, then packed into an .iconset.
ICONSET="$WORK/AppIcon.iconset"
mkdir -p "$ICONSET"
swift "$RENDER" png "$LOGO/Favicon_SkyOnWhite.svg" keep \
  "$ICONSET/icon_16x16.png:16" "$ICONSET/icon_16x16@2x.png:32" \
  "$ICONSET/icon_32x32.png:32" "$ICONSET/icon_32x32@2x.png:64" \
  "$ICONSET/icon_128x128.png:128" "$ICONSET/icon_128x128@2x.png:256" \
  "$ICONSET/icon_256x256.png:256" "$ICONSET/icon_256x256@2x.png:512" \
  "$ICONSET/icon_512x512.png:512" "$ICONSET/icon_512x512@2x.png:1024"
iconutil -c icns "$ICONSET" -o "$OUT/AppIcon.icns"

# 3. Preview for the PR: light (#ECECEC) and dark (#2B2B2B) strips. On dark the
# mark is drawn white, as macOS does for template images. Each strip shows the 1x
# and 2x icons at native pixels, and the 2x icon magnified 4x for inspection.
swift "$RENDER" png "$WORK/menubar_white.svg" white \
  "$WORK/MenuBarIconWhite.png:18" "$WORK/MenuBarIconWhite@2x.png:36"

strip() {  # strip <background> <icon1x> <icon2x> <out>
  magick -size 400x160 "xc:$1" \
    \( "$2" \) -geometry +40+71 -composite \
    \( "$3" \) -geometry +110+62 -composite \
    \( "$3" -filter point -resize 400% \) -geometry +200+8 -composite \
    "$4"
}
strip '#ECECEC' "$OUT/MenuBarIcon.png" "$OUT/MenuBarIcon@2x.png" "$WORK/light.png"
strip '#2B2B2B' "$WORK/MenuBarIconWhite.png" "$WORK/MenuBarIconWhite@2x.png" "$WORK/dark.png"
magick "$WORK/light.png" "$WORK/dark.png" -append "$PREVIEW"

echo "Done. Outputs in $OUT; preview: $PREVIEW"
