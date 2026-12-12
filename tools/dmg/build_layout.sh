#!/bin/sh
# Rebuilds the look of the .dmg window: macos/dmg/background.tiff (the picture)
# and macos/dmg/DS_Store (window size and icon places, as Finder saves them).
# Both are committed; scripts/make-dmg.sh only copies them, so a release build
# never has to drive Finder.
#
# Run by hand on a Mac after changing the picture or the places. macOS asks once
# to allow controlling Finder. The disk must have the same name as the one
# scripts/make-dmg.sh creates: Finder looks for the picture by disk name, and
# with another name the window comes up white.
#
# Usage: tools/dmg/build_layout.sh
set -eu

here="$(cd "$(dirname "$0")" && pwd)"
out="$(cd "$here/../.." && pwd)/macos/dmg"
name="happyTelex Installer"
volume="/Volumes/$name"
[ ! -e "$volume" ] || { echo "Eject the disk $name first." >&2; exit 1; }

# Not $TMPDIR: Finder saves the path of the disk image in the layout, and that
# folder's name is specific to this Mac and user.
work="$(mktemp -d /tmp/happyTelex.XXXXXX)"
mounted=0
cleanup() {
    if [ "$mounted" = 1 ]; then hdiutil detach "$volume" -force >/dev/null 2>&1 || true; fi
    rm -rf "$work"
}
trap cleanup EXIT
trap 'exit 1' INT TERM

swift "$here/render_background.swift" "$work/1x.png" 1
swift "$here/render_background.swift" "$work/2x.png" 2
mkdir -p "$out"
tiffutil -cathidpicheck "$work/1x.png" "$work/2x.png" -out "$out/background.tiff"

# Finder keys the places by file name, so an empty folder stands in for the app.
hdiutil create -quiet -size 20m -fs HFS+ -volname "$name" "$work/layout.dmg"
hdiutil attach "$work/layout.dmg" -quiet -noautoopen
mounted=1
mkdir "$volume/happyTelex.app" "$volume/.background"
ln -s /Applications "$volume/Applications"
cp "$out/background.tiff" "$volume/.background/background.tiff"

# 600 x 400 inside, plus 28 for the title bar.
osascript <<'SCRIPT'
tell application "Finder"
    tell disk "happyTelex Installer"
        open
        set w to container window
        set current view of w to icon view
        set toolbar visible of w to false
        set statusbar visible of w to false
        set bounds of w to {300, 200, 900, 628}
        set o to icon view options of w
        set arrangement of o to not arranged
        set icon size of o to 112
        set text size of o to 13
        set background picture of o to file ".background:background.tiff"
        set position of item "happyTelex.app" to {150, 190}
        set position of item "Applications" to {450, 190}
        update without registering applications
        delay 2
        close
    end tell
end tell
SCRIPT

try=0
until [ -s "$volume/.DS_Store" ]; do
    try=$((try + 1))
    [ "$try" -lt 20 ] || { echo "Finder did not save the layout" >&2; exit 1; }
    sleep 1
done
sleep 2; sync

# Finder also saves disk ids, this Mac's own among them. The repo is public:
# blank them all; the disk name is enough to find the picture.
uuid='[0-9A-F]{8}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{12}'
blank="00000000-0000-0000-0000-000000000000"
LC_ALL=C sed -E "s/$uuid/$blank/g" "$volume/.DS_Store" > "$out/DS_Store"
if LC_ALL=C grep -aEq "/Users/|var/folders|$(diskutil info / | awk '/Volume UUID/ {print $3}')" "$out/DS_Store"; then
    rm "$out/DS_Store"; echo "The layout still names this Mac" >&2; exit 1
fi
[ "$(stat -f %z "$out/DS_Store")" = "$(stat -f %z "$volume/.DS_Store")" ] || { echo "The layout changed size" >&2; exit 1; }
echo "Wrote $out/background.tiff and $out/DS_Store"
