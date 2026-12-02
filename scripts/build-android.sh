#!/usr/bin/env bash
# Build binary Rust (zhaamon-server) untuk Android ARM64 + APK-nya.
#
# PERUBAHAN dari versi lama (sebelumnya di mikumon/scripts/):
#   - Path crate diperbaiki: sekarang repo ini sendiri (dulu apps/zhaamon-server)
#   - versionName/versionCode di-generate dari Cargo.toml (dulu manual)
#   - Deteksi otomatis JDK & Gradle portable di ~/android-tools (opsional)
#   - Pakai gradlew bila ada (reproducible)
#
# Prasyarat:
#   1. rustup target add aarch64-linux-android     (sudah terpasang)
#   2. cargo install cargo-ndk                     (sudah terpasang)
#   3. Android NDK r28+ → export ANDROID_NDK_HOME  (terdeteksi otomatis)
#   4. JDK 17 + Gradle 8.x (atau pakai gradlew di android/)
#
# Penggunaan:
#   ./scripts/build-android.sh            # build rust + apk
#   ./scripts/build-android.sh --rust     # hanya binary rust
#   ./scripts/build-android.sh --apk      # hanya apk (butuh hasil --rust)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
CRATE_DIR="$ROOT"
ANDROID_DIR="$ROOT/android"
JNI_LIBS_DIR="$ANDROID_DIR/app/src/main/jniLibs/arm64-v8a"
VERSION_PROPS="$ANDROID_DIR/version.properties"

TARGET="aarch64-linux-android"
ABI="arm64-v8a"
API_LEVEL="${API_LEVEL:-24}"   # Android 7.0+
BIN_NAME="zhaamon-server"

BUILD_RUST=true
BUILD_APK=true
case "${1:-}" in
  --rust) BUILD_APK=false ;;
  --apk)  BUILD_RUST=false ;;
  "")     ;;
  *) echo "Argumen tidak dikenal: $1 (pakai --rust / --apk)"; exit 1 ;;
esac

# --- Deteksi toolchain opsional (portable di ~/android-tools) ----------------
# Gradle 8.10.2 belum mendukung JDK 24+. Utamakan JDK 17 portable bila ada,
# meskipun `java` di PATH menunjuk versi yang lebih baru (mis. JDK 27).
pick_jdk() {
  local jdk
  for jdk in "$HOME"/android-tools/jdk-17* "$HOME"/android-tools/jdk-*; do
    if [ -x "$jdk/bin/java" ]; then
      printf '%s\n' "$jdk"
      return 0
    fi
  done
  return 1
}

if JDK_DIR="$(pick_jdk)"; then
  export JAVA_HOME="$JDK_DIR"
  export PATH="$JAVA_HOME/bin:$PATH"
  echo ">> JAVA_HOME: $JAVA_HOME"
fi

if command -v java >/dev/null 2>&1; then
  JAVA_MAJOR="$(java -version 2>&1 | sed -n 's/.*version "\([0-9][0-9]*\).*/\1/p' | head -n1)"
  if [ -n "$JAVA_MAJOR" ] && [ "$JAVA_MAJOR" -ge 24 ]; then
    echo "ERROR: JDK $JAVA_MAJOR terdeteksi; Gradle 8.10.2 hanya mendukung JDK 17-23." >&2
    echo "  Set JAVA_HOME ke JDK 17, mis.: export JAVA_HOME=\$HOME/android-tools/jdk-17.0.20.1+1" >&2
    exit 1
  fi
fi

GRADLE_CMD=""
if [ -x "$ANDROID_DIR/gradlew" ]; then
  GRADLE_CMD="$ANDROID_DIR/gradlew"
elif command -v gradle >/dev/null 2>&1; then
  GRADLE_CMD="gradle"
else
  for g in "$HOME"/android-tools/gradle-*/bin/gradle; do
    if [ -x "$g" ]; then GRADLE_CMD="$g"; echo ">> Gradle: $g"; break; fi
  done
fi

# --- Cek prasyarat -----------------------------------------------------------
need() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "ERROR: '$1' tidak ditemukan. $2" >&2
    exit 1
  fi
}

if [ "$BUILD_RUST" = true ]; then
  need cargo "Install dari https://rustup.rs"
  need rustup "Install dari https://rustup.rs"
  need cargo-ndk "Jalankan: cargo install cargo-ndk"
  if ! rustup target list --installed | grep -q "^${TARGET}$"; then
    echo "ERROR: target ${TARGET} belum terpasang. Jalankan: rustup target add ${TARGET}" >&2
    exit 1
  fi
fi

if [ -z "${ANDROID_NDK_HOME:-}" ]; then
  # Coba deteksi otomatis dari lokasi SDK default.
  # (WAJIB export — cargo-ndk membacanya dari environment proses build.)
  for candidate in "$HOME"/Android/Sdk/ndk/* "$HOME"/Library/Android/sdk/ndk/*; do
    if [ -d "$candidate" ]; then
      export ANDROID_NDK_HOME="$candidate"
      echo ">> NDK terdeteksi: $ANDROID_NDK_HOME"
    fi
  done
fi
if [ -z "${ANDROID_NDK_HOME:-}" ] || [ ! -d "$ANDROID_NDK_HOME" ]; then
  echo "ERROR: ANDROID_NDK_HOME tidak di-set dan NDK tidak terdeteksi." >&2
  echo "  Install NDK lalu: export ANDROID_NDK_HOME=\$HOME/Android/Sdk/ndk/<versi>" >&2
  exit 1
fi

# --- Versi aplikasi dari Cargo.toml (satu sumber kebenaran) -------------------
VERSION="$(sed -n 's/^version *= *"\(.*\)"/\1/p' "$CRATE_DIR/Cargo.toml" | head -n1)"
if [ -z "$VERSION" ]; then
  echo "ERROR: tidak bisa membaca version dari $CRATE_DIR/Cargo.toml" >&2
  exit 1
fi
IFS='.' read -r V_MAJOR V_MINOR V_PATCH <<< "$VERSION"
# versionCode: MAJOR*10000 + MINOR*100 + PATCH → monotonik selama versi naik.
VCODE=$(( V_MAJOR * 10000 + V_MINOR * 100 + V_PATCH ))
cat > "$VERSION_PROPS" <<EOF
# DI-GENERATE oleh scripts/build-android.sh — jangan diedit manual.
versionName=$VERSION
versionCode=$VCODE
EOF
echo ">> Versi aplikasi: $VERSION (versionCode $VCODE)"

# --- 1. Build binary Rust untuk Android --------------------------------------
if [ "$BUILD_RUST" = true ]; then
  echo ">> Building ${BIN_NAME} untuk ${TARGET} (API ${API_LEVEL})..."
  (cd "$CRATE_DIR" && cargo ndk -t "$ABI" --platform "$API_LEVEL" build --release)

  BIN_PATH="$CRATE_DIR/target/${TARGET}/release/${BIN_NAME}"

  # Strip simbol agar binary lebih kecil (pakai llvm-strip milik NDK).
  STRIP="$(find "$ANDROID_NDK_HOME"/toolchains/llvm/prebuilt/*/bin -name llvm-strip 2>/dev/null | head -n1)"
  if [ -n "$STRIP" ]; then
    "$STRIP" "$BIN_PATH"
  fi

  # Kemas sebagai "native library" agar Android mengekstrak & menandainya
  # executable di nativeLibraryDir (dijalankan MainActivity lewat ProcessBuilder).
  mkdir -p "$JNI_LIBS_DIR"
  cp "$BIN_PATH" "$JNI_LIBS_DIR/lib${BIN_NAME//-/_}.so"
  ls -lh "$JNI_LIBS_DIR/lib${BIN_NAME//-/_}.so"
fi

# --- 2. Build APK ------------------------------------------------------------
if [ "$BUILD_APK" = true ]; then
  echo ">> Building APK..."
  if [ -z "$GRADLE_CMD" ]; then
    echo "ERROR: gradlew/gradle tidak ditemukan." >&2
    echo "  Jalankan dari android/: gradle wrapper  (lalu commit gradlew)," >&2
    echo "  atau install Gradle 8.9+ (butuh JDK 17)." >&2
    exit 1
  fi
  (cd "$ANDROID_DIR" && "$GRADLE_CMD" assembleDebug)
  echo ">> APK: $ANDROID_DIR/app/build/outputs/apk/debug/app-debug.apk"
fi

echo ">> Selesai."
