#!/usr/bin/env bash
# Uji acceptance Langkah 2: proses dibunuh paksa (-9) saat sedang menyimpan.
# File routers.json harus SELALU tetap JSON valid (tulis atomik: tmp + rename).
#
# Pakai: ./scripts/uji-kill9.sh [jumlah_putaran]
set -u

PUTARAN="${1:-3}"
BIN=target/debug/zhaamon-server
PORT=8911
DIR=/tmp/opencode/zhaamon-kill9

cargo build --quiet || exit 1

gagal=0
for i in $(seq 1 "$PUTARAN"); do
  rm -rf "$DIR"
  mkdir -p "$DIR"
  ZHAAMON_DATA_DIR="$DIR" "$BIN" --port "$PORT" >/dev/null 2>&1 &
  srv=$!

  # Tunggu sehat.
  for _ in $(seq 1 40); do
    curl -s -o /dev/null "http://127.0.0.1:$PORT/api/health" && break
    sleep 0.1
  done

  # Banjiri dengan penulisan (tiap POST = satu penulisan atomik).
  (
    for n in $(seq 1 200); do
      curl -s -o /dev/null -X POST "http://127.0.0.1:$PORT/api/routers" \
        -H 'Content-Type: application/json' \
        -d "{\"name\":\"r$n\",\"host\":\"10.9.$n.1\",\"port\":8728,\"username\":\"admin\",\"password\":\"x\"}"
    done
  ) &
  penulis=$!

  # Bunuh paksa di tengah-tengah penulisan.
  sleep "0.$((RANDOM % 5 + 3))"
  kill -9 "$srv" 2>/dev/null
  wait "$srv" 2>/dev/null
  kill "$penulis" 2>/dev/null
  wait "$penulis" 2>/dev/null

  # Jalankan lagi sebentar: saat start, file tmp yang tertinggal dibersihkan.
  ZHAAMON_DATA_DIR="$DIR" "$BIN" --port "$PORT" >/dev/null 2>&1 &
  srv=$!
  for _ in $(seq 1 40); do
    curl -s -o /dev/null "http://127.0.0.1:$PORT/api/health" && break
    sleep 0.1
  done
  curl -s -o /dev/null "http://127.0.0.1:$PORT/api/routers"
  kill -9 "$srv" 2>/dev/null
  wait "$srv" 2>/dev/null

  # Verifikasi isi file.
  hasil=$(python3 - "$DIR" <<'PY'
import json, pathlib, sys
d = pathlib.Path(sys.argv[1])
f = d / "routers.json"
if not f.exists():
    print("tidak ada routers.json (belum ada penulisan yang selesai)")
else:
    data = json.loads(f.read_text())
    print(f"JSON valid, versi={data['version']}, router={len(data['routers'])}")
sisa = sorted(p.name for p in d.iterdir() if p.name.startswith('.') and '.tmp-' in p.name)
print("file tmp tersisa:", sisa or "tidak ada")
PY
)
  echo "putaran $i: $hasil" | tr '\n' ' '; echo
  if ! echo "$hasil" | grep -q "JSON valid\|tidak ada routers.json"; then
    gagal=1
  fi
done

rm -rf "$DIR"
if [ "$gagal" -eq 0 ]; then
  echo "HASIL: semua putaran aman (file tidak pernah rusak)."
else
  echo "HASIL: ADA FILE RUSAK — periksa!"; exit 1
fi
