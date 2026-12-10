#!/bin/sh
# Builds happyTelex.app: the Rust core, the Swift menu bar app, the bundle
# (Info.plist and icons) and its signature. This is the only build path; CI
# runs it too (.github/workflows/build-mac.yml).
#
# Usage: scripts/build-mac.sh [--native] [--sign "<identity>"] [--keychain <file>]
#
#   (no options)        Universal app (Apple silicon and Intel), signed ad hoc.
#                       macOS asks for Accessibility again after every rebuild.
#   --native            Build only for this Mac's processor. Use this when the
#                       Rust toolchain has no Intel target (for example Rust
#                       from Homebrew). Enough for your own Mac.
#   --sign "<identity>" Sign with this certificate instead of ad hoc, normally
#                       "Happy Telex Dev" from scripts/make-dev-cert.sh. Then
#                       the Accessibility permission survives rebuilds.
#   --keychain <file>   Look for the signing certificate only in this keychain
#                       (used to test with a throwaway keychain; codesign
#                       finds it only if it is also in the keychain search
#                       list). Not needed for the login keychain.
#
# Output: macos/build/happyTelex.app
set -eu

identity="-"
keychain=""
native=0
while [ $# -gt 0 ]; do
    case "$1" in
        --sign) [ $# -ge 2 ] || { echo "--sign needs an identity name" >&2; exit 2; }
                identity="$2"; shift 2 ;;
        --keychain) [ $# -ge 2 ] || { echo "--keychain needs a file" >&2; exit 2; }
                keychain="$2"; shift 2 ;;
        --native) native=1; shift ;;
        -h|--help) sed -n '2,21p' "$0"; exit 0 ;;
        *) echo "Unknown option: $1 (try --help)" >&2; exit 2 ;;
    esac
done

root="$(cd "$(dirname "$0")/.." && pwd)"
mac="$root/macos"
target_dir="$root/target"

# --- 1. Rust core ---------------------------------------------------------
# Package.swift links the static library from target/release, so the library
# for the app (universal or native) is put there.
if [ "$native" = 1 ]; then
    cargo build --release --manifest-path "$root/Cargo.toml" -p happy_telex_core
    swift_arch=""
else
    sysroot="$(rustc --print sysroot)"
    for t in aarch64-apple-darwin x86_64-apple-darwin; do
        if [ ! -d "$sysroot/lib/rustlib/$t" ]; then
            echo "The Rust toolchain has no $t target." >&2
            echo "With rustup: rustup target add $t" >&2
            echo "Or build for this Mac only: $0 --native" >&2
            exit 1
        fi
    done
    for t in aarch64-apple-darwin x86_64-apple-darwin; do
        cargo build --release --manifest-path "$root/Cargo.toml" -p happy_telex_core --target "$t"
    done
    mkdir -p "$target_dir/release"
    lipo -create \
        "$target_dir/aarch64-apple-darwin/release/libhappy_telex_core.a" \
        "$target_dir/x86_64-apple-darwin/release/libhappy_telex_core.a" \
        -output "$target_dir/release/libhappy_telex_core.a"
    swift_arch="--arch arm64 --arch x86_64"
fi

# --- 2. Swift app ---------------------------------------------------------
# The native build (swift build without --arch) does not know that HappyTelex
# depends on libhappy_telex_core.a (the library is found through -L, not
# declared as an input), so after a change to core/ alone it keeps the old,
# already linked HappyTelex and the app ships the old engine. The universal
# build (two --arch) tracks the library and relinks by itself; the files are
# deleted there too so both paths behave the same. Deleting every linked
# HappyTelex in the release build folders forces a relink; Swift sources are
# not recompiled, so this costs only the link (under a second).
if [ -d "$mac/.build" ]; then
    find "$mac/.build" -type f -name HappyTelex -path '*/[Rr]elease/*' -delete
fi
# shellcheck disable=SC2086 # swift_arch is a list of flags
swift build -c release --package-path "$mac" $swift_arch
# shellcheck disable=SC2086
bin_dir="$(swift build -c release --package-path "$mac" $swift_arch --show-bin-path)"

# --- 3. Bundle ------------------------------------------------------------
app="$mac/build/happyTelex.app"
rm -rf "$app" "$mac/build/Happy Telex.app" # the app was called Happy Telex.app before
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin_dir/HappyTelex" "$app/Contents/MacOS/HappyTelex"
cp "$mac/Resources/MenuBarIcon.pdf" "$mac/Resources/AppIcon.icns" "$app/Contents/Resources/"

# Build number: commits on this branch, so two builds can be told apart in
# Finder's Get Info. Falls back to 1 outside git.
build_number="$(git -C "$root" rev-list --count HEAD 2>/dev/null || echo 1)"

# Keep the bundle id in step with AppIdentity.bundleID (a unit test checks
# this exact line).
cat > "$app/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleIdentifier</key><string>dev.gethappy.happytelex</string>
  <key>CFBundleName</key><string>happyTelex</string>
  <key>CFBundleDisplayName</key><string>happyTelex</string>
  <key>CFBundleExecutable</key><string>HappyTelex</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
  <key>CFBundleShortVersionString</key><string>0.1.0</string>
  <key>CFBundleVersion</key><string>$build_number</string>
  <key>LSMinimumSystemVersion</key><string>12.0</string>
  <key>LSUIElement</key><true/>
  <key>NSHumanReadableCopyright</key><string>MIT License</string>
</dict>
</plist>
PLIST
plutil -lint "$app/Contents/Info.plist" >/dev/null

# --- 4. Signature ---------------------------------------------------------
# Ad hoc ("-"): macOS ties the Accessibility permission to this exact build.
# A certificate: macOS ties it to the bundle id plus the certificate, so it
# survives rebuilds signed with the same certificate.
if [ -n "$keychain" ]; then
    codesign --force --sign "$identity" --keychain "$keychain" --timestamp=none "$app"
else
    codesign --force --sign "$identity" --timestamp=none "$app"
fi
codesign --verify --deep --strict "$app"

if [ "$identity" = "-" ]; then how="ad hoc"; else how="with \"$identity\""; fi
echo "Built ($(lipo -archs "$app/Contents/MacOS/HappyTelex"), signed $how): $app"
