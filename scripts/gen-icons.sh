#!/usr/bin/env bash
# Render SVG brand ke PNG, lalu hasilkan semua turunan ikon dari situ.
#
# Menghasilkan:
#   assets/brand/*.png                      PNG sumber dan varian latar gelap
#   android/app/src/main/res/...            ikon launcher (adaptive + legacy)
#   static/...                              favicon, apple-touch-icon, ikon PWA, logo header
#
# Jalankan ulang setiap kali sumber logo berubah. Jangan edit hasil manual.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BRAND_DIR="$ROOT/assets/brand"
SVG_DARK="$BRAND_DIR/logo.svg"
SVG_LIGHT="$BRAND_DIR/logo-light.svg"
SRC="$BRAND_DIR/logo.png"
RES="$ROOT/android/app/src/main/res"
WEB_OUT="$ROOT/assets/brand/generated/web"

BRAND_BG="#01080E"          # warna latar Android, diikuti pojok logo-dark.png
FOREGROUND_PX=432           # 108dp @ xxxhdpi
SAFE_CONTENT_PX=264         # 66dp dari 108dp (~61%) — safe zone adaptive icon

if ! command -v magick >/dev/null 2>&1; then
  echo "ERROR: ImageMagick ('magick') tidak ditemukan." >&2
  exit 1
fi
if ! command -v rsvg-convert >/dev/null 2>&1; then
  echo "ERROR: librsvg ('rsvg-convert') tidak ditemukan." >&2
  exit 1
fi
for svg in "$SVG_DARK" "$SVG_LIGHT"; do
  if [ ! -f "$svg" ]; then
    echo "ERROR: master SVG tidak ada: $svg" >&2
    exit 1
  fi
done

# PNG sumber dirender ulang dari SVG agar geometrinya tidak bisa menyimpang.
rsvg-convert -w 500 -h 500 "$SVG_DARK" -o "$SRC"
rsvg-convert -w 500 -h 500 "$SVG_LIGHT" -o "$BRAND_DIR/logo-light.png"
rsvg-convert -w 1254 -h 1254 -b "$BRAND_BG" "$SVG_DARK" -o "$BRAND_DIR/logo-dark.png"

echo ">> Sumber: $SRC"
echo ">> Android res: $RES"

# --- Android: adaptive icon ---------------------------------------------------
mkdir -p "$RES/drawable" "$RES/values" "$RES/mipmap-anydpi-v26"

# Foreground: logo di tengah kanvas 108dp dengan padding safe zone.
magick "$SRC" -resize "${SAFE_CONTENT_PX}x${SAFE_CONTENT_PX}" \
  -background none -gravity center -extent "${FOREGROUND_PX}x${FOREGROUND_PX}" \
  "$RES/drawable/ic_launcher_foreground.png"

# Monochrome (ikon tematik Android 13+): siluet putih, alpha dipertahankan.
magick "$RES/drawable/ic_launcher_foreground.png" -fill white -colorize 100 \
  "$RES/drawable/ic_launcher_monochrome.png"

cat > "$RES/values/colors.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<!-- DI-GENERATE oleh scripts/gen-icons.sh -->
<resources>
    <color name="ic_launcher_background">$BRAND_BG</color>
</resources>
EOF

for variant in ic_launcher ic_launcher_round; do
  cat > "$RES/mipmap-anydpi-v26/$variant.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<!-- DI-GENERATE oleh scripts/gen-icons.sh -->
<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">
    <background android:drawable="@color/ic_launcher_background" />
    <foreground android:drawable="@drawable/ic_launcher_foreground" />
    <monochrome android:drawable="@drawable/ic_launcher_monochrome" />
</adaptive-icon>
EOF
done

# --- Android: legacy icon (API < 26) -----------------------------------------
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

gen_legacy() { # $1 = dpi, $2 = ukuran px
  local dpi="$1" size="$2"
  local r=$(( size / 2 ))
  mkdir -p "$RES/mipmap-$dpi"

  # Kotak (dipakai launcher lama / fallback)
  magick "$SRC" -resize "${size}x${size}" \
    -background none -gravity center -extent "${size}x${size}" \
    "$RES/mipmap-$dpi/ic_launcher.png"

  # Bulat: konten di-mask dengan lingkaran.
  magick -size "${size}x${size}" xc:none -fill white \
    -draw "circle $r,$r $r,1" "$TMP/mask-$size.png"
  magick "$SRC" -resize "${size}x${size}" \
    -background none -gravity center -extent "${size}x${size}" "$TMP/content-$size.png"
  magick "$TMP/content-$size.png" "$TMP/mask-$size.png" -alpha off \
    -compose CopyOpacity -composite "$RES/mipmap-$dpi/ic_launcher_round.png"
}

for pair in mdpi:48 hdpi:72 xhdpi:96 xxhdpi:144 xxxhdpi:192; do
  gen_legacy "${pair%%:*}" "${pair##*:}"
done
echo ">> Ikon Android selesai (adaptive + $(ls -d "$RES"/mipmap-*dpi | wc -l) densitas legacy)."

# --- Web: ikon disajikan server dari static/ ---------------------------------
WEB_OUT="$ROOT/static"
mkdir -p "$WEB_OUT"
magick "$SRC" -resize 48x48    "$WEB_OUT/favicon.png"
magick "$SRC" -resize 180x180  "$WEB_OUT/apple-touch-icon.png"
magick "$SRC" -resize 192x192  "$WEB_OUT/icon-192.png"
magick "$SRC" -resize 512x512  "$WEB_OUT/icon-512.png"

# Logo header memotong ruang kosong di sekitar emblem supaya tidak terlihat
# kecil saat dipasang di topbar. Sisa margin tipis menjaga tepi tetap aman.
header_logo() { # $1 sumber, $2 tujuan
  magick "$1" -trim +repage -bordercolor none -border 24 \
    -resize 256x256 -background none -gravity center -extent 256x256 "$2"
}
header_logo "$SRC" "$WEB_OUT/logo.png"                              # tema gelap
header_logo "$BRAND_DIR/logo-light.png" "$WEB_OUT/logo-light.png"   # tema terang
cp "$WEB_OUT/logo.png" "$ROOT/logo.png"
cp "$WEB_OUT/logo-light.png" "$ROOT/logo-light.png"
echo ">> Ikon web: $WEB_OUT (favicon.png, apple-touch-icon.png, icon-192/512.png, logo.png, logo-light.png)"

echo ">> Selesai. Periksa hasilnya — ganti sumber di assets/brand/logo.png bila perlu."
