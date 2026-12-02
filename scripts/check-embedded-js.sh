#!/usr/bin/env bash
# Samakan file JS di static/ dengan daftar js_modul! di basic.rs.
# Modul yang tidak terdaftar akan 404 di APK walaupun lolos di browser.
set -euo pipefail

sumber_server="src/handlers/basic.rs"
daftar=$(mktemp)
trap 'rm -f "$daftar"' EXIT

grep -o '"[^"]*" => "[^"]*"' "$sumber_server" \
  | sed -E 's/^"([^"]*)" => "([^"]*)"$/\2\t\1/' > "$daftar"

gagal=0

while IFS=$'\t' read -r sumber nama; do
  sumber="${sumber#../../}"
  if [ ! -f "$sumber" ]; then
    printf 'FAIL entri tanpa file: %s (%s)\n' "$nama" "$sumber" >&2
    gagal=1
  fi
done < "$daftar"

while IFS= read -r berkas; do
  # File test berjalan di Node dan tidak dikirim ke APK.
  case "$berkas" in
    *.test.js) continue ;;
  esac
  if ! cut -f1 "$daftar" | sed 's#^\.\./\.\./##' | grep -Fxq "$berkas"; then
    printf 'FAIL file belum terdaftar: %s\n' "$berkas" >&2
    gagal=1
  fi
done < <(find static/js -type f -name '*.js' | sort)

if [ "$gagal" -ne 0 ]; then
  exit 1
fi

printf 'PASS semua modul JS terdaftar di js_modul!\n'
