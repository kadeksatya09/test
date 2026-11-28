# Satopia Server

Port dari [`GTV3.cpp` (GuckTubeYT/gtps)](https://github.com/GuckTubeYT/gtps/blob/master/GTV3.cpp)
supaya bisa di-build & jalan di **Linux, Termux (Android), dan Android NDK**, dengan branding **Satopia**.

> Lisensi: kode asli GTPS © 2018 Growtopia Noobs berlisensi **AGPL-3.0**.
> Kalau kamu menjalankan server ini untuk publik, source code (termasuk modifikasimu)
> wajib dibagikan juga. Kredit asli tetap dipertahankan di console & in-game.

## Yang diubah dari GTV3.cpp
- Bisa compile di Linux/Android (GCC & Clang): header Windows-only (`stdafx.h`, `windows.h`, `conio.h`)
  hanya dipakai di Windows, `_byteswap_ulong` diganti `__builtin_bswap32` (aman di ARM 32/64-bit).
- bcrypt, ENet, dan JSON tidak lagi di-`#include` sebagai `.cpp`, tapi dibundel di `third_party/`
  dan di-build lewat CMake (tidak perlu download apa-apa lagi).
- Branding **Satopia**: banner console, Store, Gazette, dan pesan login.
- `config.json` sekarang punya `server_name`, `motd`, dan `discord` (opsional, tombol di Gazette).
- Typo `nend_dialog` di Gazette diperbaiki jadi `end_dialog`.

## Build & jalan

### Termux (langsung di HP Android)
```bash
pkg install git clang cmake make
git clone <repo-ini> && cd test/satopia-server
./build.sh
cp /sdcard/Download/items.dat .   # items.dat wajib, ambil dari versi client yang kamu pakai
./run.sh
```

### Linux / VPS
```bash
sudo apt install build-essential cmake
./build.sh && ./run.sh
```

### Android NDK (untuk dibundel ke APK Satopia milikmu)
```bash
export ANDROID_NDK_HOME=/path/ke/android-ndk
./build-android-ndk.sh arm64-v8a 24     # atau armeabi-v7a
```
Hasilnya binary `build-android-arm64-v8a/satopia-server`. Di aplikasi Android-mu, taruh binary itu
sebagai `libsatopia.so` di `jniLibs/arm64-v8a/` (supaya ikut ter-extract & executable), lalu jalankan
dengan `ProcessBuilder` dari `applicationInfo.nativeLibraryDir`, dengan working directory berisi
`config.json`, `items.dat`, `players/`, `worlds/`.

## File yang dibutuhkan saat runtime
| File | Keterangan |
|---|---|
| `config.json` | port (default UDP **17091**), nama server, MOTD, link Discord |
| `items.dat` | wajib, harus sesuai versi client |
| `CoreData.txt`, `Descriptions.txt` | opsional (database item) |
| `players/`, `worlds/` | dibuat otomatis oleh `run.sh` |
| `growtopia/server_data.php` | disajikan oleh web server HTTP kamu (port 80/443); ganti `127.0.0.1` dengan IP server |

## Catatan
- Server pakai **UDP 17091** (ENet + CRC32 + range coder). Buka port itu di firewall/VPS.
- Kode ini dari 2018: protokol & `items.dat` hanya cocok dengan client versi lama (sekitar v2.98x).
