#!/usr/bin/env bash
# Periksa batas ukuran file Rust. Skrip ini hanya membaca.
set -euo pipefail

batas=400
gagal=0

while IFS= read -r berkas; do
  jumlah=$(wc -l < "$berkas")
  if [ "$jumlah" -gt "$batas" ]; then
    printf 'FAIL %s: %s baris\n' "$berkas" "$jumlah" >&2
    gagal=1
  fi
done < <(find src -type f -name '*.rs' | sort)

if [ "$gagal" -ne 0 ]; then
  exit 1
fi

printf 'PASS semua file .rs maksimal %s baris\n' "$batas"
