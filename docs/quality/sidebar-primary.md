# Bukti primary oranye kemerahan dan sidebar neo-brutalism

Tanggal: 2026-11-30. Lingkup: frontend CSS, satu warna native, dan dokumentasi arah visual. Tidak ada perubahan logika rute atau i18n.

Catatan 2026-12-02: 36 langkah klik sudah dijalankan dan dicatat di
`docs/quality/click-through.md`. Pernyataan gate FAIL di dokumen ini adalah
catatan tanggal dokumen; status terbaru ada di `docs/quality/final-gate.md`.

## Baseline

- `static/app.css` memakai `--primary: #FF993D` pada tema gelap dan `--primary: var(--yellow)` (`#FFDF5D`) pada tema terang. Warna aksi primer dan menu aktif berbeda antar tema.
- `--secondary: #FF7959` dipakai sebagai aksi destruktif solid, sehingga warna yang sama punya dua peran berbeda.
- `DESIGN.md` menyebut "oranye pada tema gelap dan kuning pada tema terang".
- Item sidebar aktif memakai isian `var(--primary)` dan teks tebal, tetapi tidak memakai garis atau bayangan. Aturan `.nav .nav-item` menimpa border menjadi 0, sehingga item aktif tidak punya kotak tebal seperti panel lain.
- `android/app/src/main/res/values/themes.xml` memakai `#FF993D` untuk `zhaamon_primary` pada splash gelap.

## Keputusan pemilik

| Pertanyaan | Jawaban |
| --- | --- |
| Cakupan warna | Kedua tema |
| Nuansa | `#FF7959` |
| Gaya sidebar | Item aktif kotak tebal, item lain tetap rata |

## Perubahan

1. `static/app.css`: `--primary` jadi `#FF7959` di `:root` dan di `:root[data-theme="light"]`. Token `--secondary` dihapus karena tidak ada lagi pemakaiannya.
2. `static/app.css`: aksi destruktif solid sekarang memakai `--danger` dan `--on-danger` supaya tidak bertabrakan dengan primary. Kontrasnya dihitung ulang pada tabel berikut.
3. `static/app.css`: `.nav .nav-item` memakai `border: 2px solid transparent` agar semua item punya kotak dengan ukuran sama. Item aktif di sidebar memakai `border-color: var(--border)` dan `box-shadow: var(--shadow-sm)`, yaitu garis 2 px dan bayangan padat 3 px sesuai dial neo-brutalism. Item tidak aktif tetap polos supaya daftar mudah dipindai.
4. `android/app/src/main/res/values/themes.xml`: `zhaamon_primary` jadi `#FF7959`. Logika splash tidak diubah: tema terang tetap memakai `textColor` karena oranye di atas `#F5F0E8` hanya 2.28:1, sementara tinta 15.8:1.
5. `DESIGN.md`: tabel palet, dua butir arah visual, dan keputusan pemilik nomor 4 diperbarui. `docs/quality/neo-brutalism.md` diberi catatan bahwa catatan lama tentang kuning pada tema terang sudah digantikan.

## Kontras

Diukur dengan pemeriksaan kontras WCAG pada pasangan warna yang benar-benar dipakai.

| Pasangan | Rasio | Hasil |
| --- | --- | --- |
| Teks `#171717` di atas primary `#FF7959` | 6.94:1 | AA normal |
| Primary `#FF7959` di atas permukaan gelap `#242424` | 6.01:1 | AA normal |
| Primary `#FF7959` di atas `#2D2D2D` | 5.33:1 | AA normal |
| Danger gelap `#FF5B47` di atas pelapis `#3A2824` | 4.53:1 | AA normal |
| Danger gelap `#FF5B47` dengan teks `#171717` | 6.41:1 | AA normal |
| Danger terang `#902E19` dengan teks `#FFFFFF` | 8.11:1 | AA normal |
| Danger terang `#902E19` di atas pelapis `#FFE2D9` | 6.61:1 | AA normal |

Tema terang tetap memakai `--accent-text: var(--ink)` untuk tautan dan penanda, jadi oranye tidak dipakai sebagai teks di atas permukaan putih. Oranye di atas `#FFFFFF` hanya 2.58:1 dan sengaja dihindari.

## Hasil pemeriksaan

| Perintah | Hasil |
| --- | --- |
| `cargo fmt --check` | PASS |
| `cargo test` | PASS, 111 unit, 5 integrasi, 2 ignored |
| `cargo clippy --all-targets` | PASS |
| `npm test` | PASS, 84 test |
| `npm run check` | PASS, assets, i18n, size, icons |
| `git diff --check` | PASS |

Pemeriksaan tambahan:

- 0 kemunculan `var(--secondary)` pada `static/app.css`.
- 0 kemunculan `#FF993D` pada `static/app.css` dan `themes.xml`.
- `--primary: #FF7959` muncul dua kali, masing-masing pada tema gelap dan terang.
- Aturan item aktif sidebar memakai `var(--border)` dan `var(--shadow-sm)`, bukan nilai hardcode.

## Gate

- Perubahan warna dan sidebar: PASS untuk pemeriksaan otomatis dan kontras di atas. Pemeriksaan visual manual belum dijalankan.
- `index.html` dan `app.css` masuk ke binary Rust lewat `include_str!`. Sebelum distribusi APK, jalankan `./scripts/build-android.sh` lalu `assembleRelease` dengan JDK 17. Build APK belum dijalankan pada sesi ini.
- Delivery Gate keseluruhan: FAIL. 36 langkah di `docs/quality/click-through.md` masih BELUM, termasuk pemeriksaan visual manual pada dua tema. Tidak ada klaim lulus klik manual di dokumen ini.
