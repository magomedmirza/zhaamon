# ZhaaMon — Aplikasi Android

APK ini membawa **binary Rust** (`zhaamon-server`, axum) di dalamnya. Saat app
dibuka, binary dijalankan sebagai proses lokal, lalu UI dimuat di **WebView**
yang berada di dalam aplikasi (bukan browser terpisah).

```
android/app/src/main/jniLibs/arm64-v8a/libzhaamon_server.so   ← binary Rust (dihasilkan scripts/build-android.sh)
android/app/src/main/kotlin/zhaamon/zhaa/web/id/MainActivity.kt   ← menjalankan binary + WebView + jembatan Android.*
android/app/src/main/res/                                     ← ikon launcher (di-generate scripts/gen-icons.sh)
scripts/build-android.sh                                      ← build binary + APK
scripts/gen-icons.sh                                          ← generate ikon dari assets/brand/logo.png
```

## Cara kerja pengemasan

Android hanya mau mem-*extract* file `lib*.so` dari APK ke direktori app yang
**executable** (`nativeLibraryDir`). Karena itu binary Rust diganti nama menjadi
`libzhaamon_server.so` dan ditaruh di `jniLibs/arm64-v8a/`. `MainActivity`
menjalankannya lewat `ProcessBuilder` — tanpa root, tanpa Termux.

> `packaging { jniLibs { useLegacyPackaging = true } }` di
> `app/build.gradle.kts` **wajib** aktif, kalau tidak `.so` tidak diekstrak dan
> app akan bilang "Binary server tidak ditemukan".

## Prasyarat

| Kebutuhan | Status di mesin dev |
|-----------|---------------------|
| Rust + `rustup target add aarch64-linux-android` | ✅ terpasang |
| `cargo-ndk` | ✅ terpasang |
| Android NDK r28c | ✅ `$HOME/Android/Sdk/ndk/r28c` (terdeteksi otomatis oleh script) |
| JDK 17 | ✅ `$HOME/android-tools/jdk-17.0.20.1+1` (terdeteksi otomatis) |
| Gradle | pakai `./gradlew` (wrapper sudah ada) |

## Build

```bash
./scripts/build-android.sh          # build binary Rust + APK
./scripts/build-android.sh --rust   # hanya binary Rust
./scripts/build-android.sh --apk    # hanya APK (butuh hasil --rust)
```

`versionName`/`versionCode` **di-generate dari `Cargo.toml`** oleh script
(→ `android/version.properties`, tidak di-commit). Jadi menaikkan versi cukup
mengubah `version` di `Cargo.toml`.

Output APK:
```
android/app/build/outputs/apk/debug/app-debug.apk
```

Install ke HP:
```bash
$HOME/Android/Sdk/platform-tools/adb install -r android/app/build/outputs/apk/debug/app-debug.apk
```

## Ikon

Ikon launcher **tidak diedit manual** — semuanya di-generate dari
`assets/brand/logo.png` (lihat [`assets/brand/SOURCE.md`](../assets/brand/SOURCE.md)):

```bash
./scripts/gen-icons.sh
```

Menghasilkan adaptive icon (`mipmap-anydpi-v26` + foreground/monochrome),
ikon legacy 5 densitas, sekaligus favicon/ikon web di `static/`.

## Jembatan UI ↔ Android

WebView tidak mendukung `window.print()` dan unduhan blob. `MainActivity`
menyuntikkan objek `Android.*` yang dipakai
[`static/bridge.js`](../static/bridge.js):

| Fungsi | Perilaku di APK |
|--------|-----------------|
| `Android.printPage()` | cetak lewat `PrintManager` |
| `Android.share(teks, judul)` | lembar berbagi Android |
| `Android.saveFile(nama, mime, base64)` | simpan CSV (MediaStore di Android 10+, folder app di bawahnya) |
| `Android.toast(pesan)` | pesan singkat |
| `Android.version()` | `versionName` aplikasi |

Di browser biasa `bridge.js` otomatis memakai implementasi web
(`navigator.share`, `<a download>`), jadi UI yang sama jalan di desktop.

## Batasan saat ini

- **ARM64 saja** (`arm64-v8a`). Menambah ABI = tambah `abiFilters` + target Rust.
- Server berhenti bila app di-swipe away (belum pakai foreground service).
- Belum ada splash screen khusus (overlay status + progress sederhana).
- Cleartext HTTP hanya diizinkan untuk `127.0.0.1`/`localhost`
  (`res/xml/network_security_config.xml`) — bukan global.
- `minSdk 24` (Android 7.0+), `targetSdk 35`.

## Troubleshooting

| Gejala | Solusi |
|--------|--------|
| App bilang "Binary server tidak ditemukan" | Jalankan `./scripts/build-android.sh --rust` lalu build ulang APK. Pastikan `useLegacyPackaging = true` masih aktif. |
| `gagal bind ... Address already in use` | Proses lama masih hidup: buka ulang app, atau `adb shell pkill -f zhaamon-server` |
| `Could not find any NDK` | `export ANDROID_NDK_HOME=$HOME/Android/Sdk/ndk/r28c` (script mencoba deteksi otomatis) |
| Halaman putih / tidak memuat | Cek log: `adb shell run-as zhaamon.zhaa.web.id cat files/server.log` |
| Ikon masih default Android | Jalankan `./scripts/gen-icons.sh` lalu build ulang APK |
| `Execution failed` saat Gradle | Pastikan JDK 17 dan `compileSdk 35` ter-install |
