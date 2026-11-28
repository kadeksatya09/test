#!/usr/bin/env bash
# Build Satopia server untuk Linux / Termux (Android).
# Termux: pkg install clang cmake make
set -e
cd "$(dirname "$0")"
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build -j"$(nproc 2>/dev/null || echo 2)"
echo "Selesai: build/satopia-server"
