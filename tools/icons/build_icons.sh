#!/bin/bash
# Regenerates the Happy Telex icon files from the SVG artwork in assets/logo/.
#
# REQUIRES macOS: AppIcon.icns is built with `iconutil`, and the SVGs are rendered
# with AppKit through `swift` (tools/icons/render_svg.swift). Nothing else needs
# installing (no rsvg-convert). Renderer: NSImage draws each SVG at the exact pixel
# size, so every size is rendered from the vector source, not resampled.
#
# Inputs, both unchanged from the Happy Solutions logo kit v1.4:
#   assets/logo/Mark_SkyNavy.svg         app icon (blue mark); the script puts it on
#                                        a white rounded tile
#   assets/logo/Favicon_WhiteSky.svg     menu bar mark, without its blue tile
# Outputs: macos/Resources/MenuBarIcon.png      18 px  (template, black + alpha)
#          macos/Resources/MenuBarIcon@2x.png   36 px  (template, black + alpha)
#          macos/Resources/MenuBarIcon.pdf      vector template
#          macos/Resources/AppIcon.icns         16 to 1024 px, 1x and 2x
#          a menu bar preview PNG in the temp folder (to look at, not committed)
#
# The menu bar uses the favicon's shape, not the kit's thin Mark_*.svg: at 18 px a
# 14-unit stroke renders at about 1.3 px and the horizontal bars come out grey, and
# thickening the mark would close its 14-unit gaps. The favicon has 22-unit strokes
# and gaps.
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

# 1. Menu bar mark: the favicon without its tile, pure black (template image).
# The swaps below are plain text substitutions; stop if the source no longer
# matches them, instead of silently producing a filled or coloured icon.
TILE='<rect [^>]*fill="#1673C4"/>'
SOURCE="$LOGO/Favicon_WhiteSky.svg"
for needle in "$TILE" 'stroke="#FFFFFF"'; do
  if ! grep -q "$needle" "$SOURCE"; then
    echo "Favicon_WhiteSky.svg no longer contains $needle; update build_icons.sh." >&2
    exit 1
  fi
done
sed -e "s|$TILE||" -e 's/#FFFFFF/#000000/' "$SOURCE" > "$WORK/menubar_black.svg"
sed -e "s|$TILE||" "$SOURCE" > "$WORK/menubar_white.svg"

swift "$RENDER" png "$WORK/menubar_black.svg" black \
  "$OUT/MenuBarIcon.png:18" "$OUT/MenuBarIcon@2x.png:36"

swift "$RENDER" pdf "$WORK/menubar_black.svg" "$OUT/MenuBarIcon.pdf" 18

# 2. App icon: every size rendered from the SVG, then packed into an .iconset.
ICONSET="$WORK/AppIcon.iconset"
mkdir -p "$ICONSET"
# The tile is 824 of 1024 units with an empty margin, Apple's grid for Mac icons, so
# the icon is as big as its neighbours in the Dock. The mark takes 62% of the tile's
# height. The thin grey edge keeps the white tile visible on a white window.
MARK="$(sed -n 's|^<svg[^>]*>\(<g .*</g>\)</svg>$|\1|p' "$LOGO/Mark_SkyNavy.svg")"
if [[ "$MARK" != *'stroke="#1A8FE3"'* ]]; then
  echo "Mark_SkyNavy.svg is no longer one blue <g>; update build_icons.sh." >&2
  exit 1
fi
cat > "$WORK/app_icon.svg" <<SVG
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024"><rect x="103" y="103" width="818" height="818" rx="182" fill="#FFFFFF" stroke="#D3DCE6" stroke-width="6"/><g transform="translate(192 192) scale(3.2)">$MARK</g></svg>
SVG
swift "$RENDER" png "$WORK/app_icon.svg" keep \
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
