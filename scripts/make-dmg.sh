#!/bin/sh
# Packs macos/build/happyTelex.app into macos/build/happyTelex.dmg, next to a
# shortcut to Applications, then opens the .dmg and checks what is inside.
# Run scripts/build-mac.sh first. The signature is whatever build-mac.sh gave
# the app; this script does not sign.
#
# Usage: scripts/make-dmg.sh
set -eu

root="$(cd "$(dirname "$0")/.." && pwd)"
app="$root/macos/build/happyTelex.app"
dmg="$root/macos/build/happyTelex.dmg"
[ -d "$app" ] || { echo "No $app. Run scripts/build-mac.sh first." >&2; exit 1; }

work="$(mktemp -d)"
mounted=0
cleanup() {
    if [ "$mounted" = 1 ]; then hdiutil detach "$work/mnt" -force >/dev/null 2>&1 || true; fi
    rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 1' INT TERM

mkdir "$work/disk" "$work/mnt"
ditto "$app" "$work/disk/happyTelex.app"
ln -s /Applications "$work/disk/Applications"

# hdiutil sometimes fails with "Resource busy" while Spotlight looks at the
# new disk, so try a few times.
try=1
until hdiutil create -quiet -ov -volname "happyTelex" -srcfolder "$work/disk" \
        -fs HFS+ -format UDZO "$dmg"; do
    [ "$try" -lt 4 ] || { echo "hdiutil could not create the .dmg" >&2; exit 1; }
    try=$((try + 1)); sleep 3
done

hdiutil attach "$dmg" -quiet -readonly -nobrowse -mountpoint "$work/mnt"
mounted=1
codesign --verify --deep --strict "$work/mnt/happyTelex.app"
[ "$(readlink "$work/mnt/Applications")" = "/Applications" ] || { echo "No Applications shortcut in the .dmg" >&2; exit 1; }

echo "Packed: $dmg"
