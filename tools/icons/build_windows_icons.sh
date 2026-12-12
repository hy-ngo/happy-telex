#!/bin/bash
# Regenerates the Windows icons (windows/resources/*.ico) from assets/logo/.
# REQUIRES macOS (AppKit, through render_svg.swift) and ImageMagick (`magick`,
# only to pack the PNGs into .ico files). The results are committed.
#
#   app.ico              the app icon: blue mark on a white rounded tile (D66)
#   tray-dark.ico        tray mark for a light taskbar
#   tray-light.ico       tray mark for a dark taskbar
#   tray-*-dim.ico       the same while happyTelex is off or paused
#
# The tray uses the favicon's shape, whose thick strokes stay readable at 16 px.

set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
LOGO="$ROOT/assets/logo"
OUT="$ROOT/windows/resources"
RENDER="$ROOT/tools/icons/render_svg.swift"
WORK="$(mktemp -d "${TMPDIR:-/tmp}/happy-telex-win-icons.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

# pack <svg> <out.ico> <size>...
pack() {
  local svg="$1" out="$2"; shift 2
  local args=() files=()
  for s in "$@"; do
    args+=("$WORK/$s.png:$s"); files+=("$WORK/$s.png")
  done
  swift "$RENDER" png "$svg" keep "${args[@]}"
  magick "${files[@]}" "$out"
}

MARK="$(sed -n 's|^<svg[^>]*>\(<g .*</g>\)</svg>$|\1|p' "$LOGO/Mark_SkyNavy.svg")"
SMALL="$(sed -n 's|^<svg[^>]*><rect [^>]*/>\(<g .*</g>\)</svg>$|\1|p' "$LOGO/Favicon_WhiteSky.svg")"
if [[ "$MARK" != *'stroke="#1A8FE3"'* || "$SMALL" != *'stroke="#FFFFFF"'* ]]; then
  echo "The logo files no longer look as expected; update $0." >&2
  exit 1
fi

svg() { echo "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 1024 1024\" width=\"1024\" height=\"1024\">$1</svg>"; }

svg "<rect x=\"24\" y=\"24\" width=\"976\" height=\"976\" rx=\"200\" fill=\"#FFFFFF\" stroke=\"#D3DCE6\" stroke-width=\"8\"/><g transform=\"translate(132 132) scale(3.8)\">$MARK</g>" > "$WORK/app.svg"
pack "$WORK/app.svg" "$OUT/app.ico" 16 20 24 32 40 48 64 256

for tone in dark light; do
  [[ $tone == dark ]] && colour="#1B1B1B" || colour="#FFFFFF"
  mark="${SMALL//#FFFFFF/$colour}"
  svg "$mark" > "$WORK/$tone.svg"
  svg "<g opacity=\"0.4\">$mark</g>" > "$WORK/$tone-dim.svg"
  pack "$WORK/$tone.svg" "$OUT/tray-$tone.ico" 16 20 24 32 40 48
  pack "$WORK/$tone-dim.svg" "$OUT/tray-$tone-dim.ico" 16 20 24 32 40 48
done
echo "Done: $OUT"
