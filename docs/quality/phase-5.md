# Fase 5: migrasi literal UI ke katalog

Tanggal: 2026-11-30

Catatan 2026-12-02: uji klik manual 36 langkah yang disebut belum dijalankan di
dokumen ini sudah dijalankan dan dicatat di
`docs/quality/click-through.md`. Status gate terbaru ada di
`docs/quality/final-gate.md`.

## Baseline

Angka awal diambil dari `docs/quality/phase-4.md` dan working tree sebelum batch Fase 5 dimulai.

| Ukuran | Sebelum | Sesudah |
| --- | ---: | ---: |
| Key per bahasa | 55 | 667 |
| Test JavaScript lulus | 70 | 75 |
| File JS produksi | 47 | 47 |
| Baris JS produksi | 4.692 | 6.130 |
| File test JavaScript | 12 | 12 |
| `check:i18n` | PASS | PASS |
| Literal UI tersisa di target batch | belum diukur | 0 |
| Test Rust unit | 107 | 107 |
| Test Rust integrasi | 3 | 3 |
| File `.rs` terbesar | 372 baris | 372 baris |

Pertambahan 612 key berasal dari 38 key umum yang dipakai lintas halaman, satu key `common.unlimited`, dan 573 key baru dari empat batch. Tidak ada modul JS baru. Pertambahan baris terutama berasal dari katalog 667 pasang key per bahasa.

## Perubahan

### 1. Pemeriksa literal dan pengecualian teknis

- `scripts/check-i18n.mjs` kini menerima `--batch=1` sampai `--batch=4` dan memeriksa literal UI pada target tiap batch.
- Pemeriksa mengabaikan komentar, kelas CSS, selector, URL, format teknis, dan konstanta kontrak API.
- `scripts/allow-duplicates.json` memuat daftar pengecualian teknis, termasuk `voucher-remove no-print` dan nilai API lama `tidak ada`. Keduanya bukan teks UI yang diterjemahkan.
- Lima test baru di `scripts/check-i18n.test.mjs` menguji nomor baris, pengecualian, komentar, dan pembagian target empat batch tanpa tumpang tindih.

### 2. Batch 1: shell, navigasi, halaman tentang, router

- 104 key baru memakai namespace `shell.*`, `about.*`, `routers.*`, `ui.*`, `field.*`, `dialog.*`, dan `group.*`.
- Atribut dan teks `static/index.html` yang tidak bisa memanggil `t()` kini memakai key. `locale.js` menyamakan meta description, skip link, aria-label topbar, label pemilih router, sidebar, dan navigasi bawah lewat `syncShell()`.
- `routes.js` sekarang hanya menyimpan `labelKey`, `shortKey`, dan `groupKey`. Literal `label` dan `short` lama dihapus. Tes rute diperbarui untuk memeriksa keunikan `labelKey` dan keberadaan `groupKey`.
- `navigation-logic.js` mendapat `groupOf(route, t)` sehingga judul grup sidebar dan sheet memakai katalog.
- Deskripsi panjang halaman tentang diterjemahkan penuh. Tidak ada pemotongan teks.

### 3. Batch 2: profil, voucher, cetak

- 120 key baru memakai namespace `profiles.*`, `vouchers.*`, dan `print.*`.
- Label field, hint, placeholder, pesan validasi, toast, dan konfirmasi memakai katalog.
- Pesan voucher sebagian gagal dan batas jumlah voucher tetap memakai key lama yang sudah ada.
- Satu tanda kurung yang hilang di `vouchers.js` ditemukan lewat `node --check` dan diperbaiki.

### 4. Batch 3: pengguna, host, binding, queue, log

- 211 key baru memakai namespace `users.*`, `active.*`, `binding.*`, `queues.*`, dan `log.*`.
- Label yang sama lintas halaman memakai satu key, misalnya `binding.mac`. `common.*` dan `nav.short.*` dipakai ulang bila sudah tersedia.
- Penjelasan auto-sync, limit, dan monitor queue diterjemahkan penuh.
- Nilai API backend `tidak ada` sengaja tetap menjadi perbandingan teknis sampai Fase 6.

### 5. Batch 4: NTP, jadwal, script, setup, dashboard

- 138 key baru memakai namespace `ntp.*`, `scheduler.*`, `scripts.*`, `dashboard.*`, dan `setup.*`.
- Peringatan setup yang sudah ada dipakai ulang. Panel setup, kartu dashboard, dan kolom sistem memakai katalog.

### 6. Perapian ASCII

- placeholder data kosong berupa em dash diganti `t('common.not_available')`.
- placeholder tanpa batas berupa simbol tak hingga diganti `t('common.unlimited')`.
- pemisah berupa middle dot diganti hyphen ASCII.
- elipsis unicode diganti tiga titik.
- Setelah perapian, tidak ada karakter non-ASCII maupun em/en dash pada baris yang ditambahkan Fase 5.

## Test

`npm test` menjalankan 75 test, naik dari 70 pada Fase 4. Lima test baru menguji pemeriksa literal. Test lama tetap hijau, termasuk test yang memeriksa struktur rute dan `labelKey`.

`cargo test` menjalankan 107 test unit dan 3 test integrasi `tests/api_contract.rs`. Dua test router nyata tetap ignored. Tidak ada perubahan Rust pada Fase 5.

`node --check` dijalankan pada seluruh berkas `static/js/**/*.js` dan lolos tanpa error. Pemeriksaan ini menangkap dua tanda kurung yang hilang lebih awal, di `vouchers.js` dan `about.js`.

## Hasil pemeriksaan

| Perintah | Hasil |
| --- | --- |
| `cargo fmt --check` | PASS, exit 0 |
| `cargo test` | PASS, 107 unit lulus, 3 integrasi lulus, 0 gagal, 2 ignored |
| `cargo clippy --all-targets` | PASS, tanpa warning |
| `npm test` | PASS, 75 lulus, 0 gagal |
| `npm run check:assets` | PASS, 47 modul produksi terdaftar di `js_modul!` |
| `npm run check:i18n` | PASS, 667 key `id` dan 667 key `en` sejajar, literal UI bersih |
| `npm run check:size` | PASS, semua file `.rs` maksimal 400 baris |
| `node scripts/check-i18n.mjs --batch=1` | PASS |
| `node scripts/check-i18n.mjs --batch=2` | PASS |
| `node scripts/check-i18n.mjs --batch=3` | PASS |
| `node scripts/check-i18n.mjs --batch=4` | PASS |
| `node --check` pada semua berkas JS | PASS |
| `git diff --check` | PASS, tidak ada masalah whitespace |

`git diff` pada baris yang ditambahkan tidak memuat karakter non-ASCII, em dash, maupun en dash.

## Keyboard, tema, dan responsif

| Area | Bukti |
| --- | --- |
| Semua 17 rute | `labelKey`, `shortKey`, dan `groupKey` mengarah ke katalog. `routes.test.js` memeriksa keunikan dan keberadaannya. |
| Ganti bahasa | `applyLocale()` memanggil `syncShell()`, lalu membangun ulang navigasi dan merender rute tanpa reload. |
| Atribut aksesibel | Meta description, skip link, aria-label topbar, router picker, sidebar, dan bottom nav disamakan lewat `syncShell()` dan diuji di `locale.test.js`. |
| Dua tema | Tidak ada token warna, radius, bayangan, atau aset baru. Perubahan hanya pada teks dan placeholder. |
| Target sentuh | Tidak ada perubahan struktur tombol atau CSS. |
| Responsif | Tidak ada perubahan CSS. Daftar klik manual di `docs/quality/click-through.md` belum dijalankan dan tidak diklaim lulus. |

## Batas fase ini

- Uji klik manual pada perangkat belum dijalankan. `docs/quality/click-through.md` berisi 36 langkah dan status BELUM untuk semua bagian.
- Nilai API backend seperti `tidak ada` masih menjadi kontrak teknis. Migrasi kode pesan backend dan string Android ada di Fase 6.
- Beberapa komentar lama masih memakai karakter non-ASCII. Komentar itu tidak diubah Fase 5 dan tidak dihitung sebagai teks baru.
- Contoh teks teknis seperti `ZHAAEXP`, `RouterOS`, `MAC`, `NTP`, dan `LIMIT SYNC` sengaja tetap apa adanya di dalam kalimat terjemahan.

## Delivery Gate Fase 5: PASS untuk otomasi

- Semua perintah wajib lolos dan angka di atas berasal dari eksekusi nyata.
- Katalog `id` dan `en` sejajar pada 667 key dengan placeholder yang sama.
- Checker literal per batch lolos tanpa sisa literal UI pada target yang ditentukan.
- Tidak ada aset, ikon, warna, radius, atau bayangan baru.
- Teks baru memakai ASCII. Tidak ada em dash maupun en dash pada baris baru.
- Kompatibilitas backend terjaga. Tidak ada field API yang dihapus atau diubah.
- Uji klik manual tidak diklaim lulus. Statusnya tetap BELUM di `docs/quality/click-through.md` dan menjadi bagian dari penutupan Fase 6.
