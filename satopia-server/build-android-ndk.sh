#!/usr/bin/env bash
# Cross-compile ke binary Android native (arm64-v8a default) pakai Android NDK.
# Pakai ini kalau server mau dibundel di dalam APK Satopia kamu sendiri.
#   export ANDROID_NDK_HOME=/path/ke/android-ndk
#   ./build-android-ndk.sh [abi] [api]
set -e
cd "$(dirname "$0")"
: "${ANDROID_NDK_HOME:?Set ANDROID_NDK_HOME ke folder Android NDK}"
ABI="${1:-arm64-v8a}"
API="${2:-24}"
cmake -S . -B "build-android-$ABI" \
  -DCMAKE_TOOLCHAIN_FILE="$ANDROID_NDK_HOME/build/cmake/android.toolchain.cmake" \
  -DANDROID_ABI="$ABI" -DANDROID_PLATFORM="android-$API" \
  -DCMAKE_BUILD_TYPE=Release
cmake --build "build-android-$ABI" -j"$(nproc 2>/dev/null || echo 2)"
echo "Selesai: build-android-$ABI/satopia-server"
