#!/usr/bin/env bash
# Builds the Rust core (core/) as a static library for each Android ABI the
# app ships, and copies it to OUT_DIR/<abi>/libhappy_telex_core.a, where the
# app's CMake build links it into libhappytelex_jni.so.
#
# Run by the Gradle task buildRustCore. Needs Rust and the Android targets:
#   rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
# A static library needs no linker, so the Android NDK is not used here.
set -euo pipefail

out="${1:?usage: build-android-core.sh OUT_DIR}"
root="$(cd "$(dirname "$0")/.." && pwd)"
export PATH="$HOME/.cargo/bin:$PATH" # Android Studio may not have it

for pair in arm64-v8a:aarch64-linux-android armeabi-v7a:armv7-linux-androideabi x86_64:x86_64-linux-android; do
  abi="${pair%%:*}"
  triple="${pair#*:}"
  cargo build --manifest-path "$root/Cargo.toml" -p happy_telex_core --lib --release --target "$triple"
  mkdir -p "$out/$abi"
  cp "$root/target/$triple/release/libhappy_telex_core.a" "$out/$abi/libhappy_telex_core.a"
done
