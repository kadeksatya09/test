#!/usr/bin/env bash
# Jalankan server dari folder ini (butuh config.json, items.dat opsional).
set -e
cd "$(dirname "$0")"
mkdir -p players worlds
[ -f items.dat ] || echo "PERINGATAN: items.dat belum ada, salin items.dat ke folder ini."
exec ./build/satopia-server
