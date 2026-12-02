# Fase 4: infrastruktur i18n

Tanggal: 2026-11-30

## Baseline

Angka awal diambil dari `docs/quality/phase-3.md` dan pemeriksaan working tree sebelum perubahan Fase 4.

| Ukuran | Sebelum | Sesudah |
| --- | ---: | ---: |
| Test Rust lulus | 103 | 110 |
| Test Rust ignored | 2 | 2 |
| File JS produksi | 42 | 47 |
| Baris JS produksi | 4.304 | 4.692 |
| File test JavaScript | 7 | 12 |
| Test JavaScript lulus | 35 | 70 |
| Modul JS terdaftar di `js_modul!` | 42 | 47 |
| `check:i18n` | SKIP sesuai rencana | PASS |
| File `.rs` terbesar | 368 baris | 372 baris |

Lima modul produksi baru adalah tiga berkas katalog dan pintu terjemahan, satu modul logika i18n, dan satu modul `locale.js`. Lima berkas test baru menambah 35 kasus. Pertambahan baris JS terutama berasal dari katalog 55 pasang key dan test kontrak yang menyertainya. Tidak ada modul lama yang dihapus.

## Perubahan

### 1. Katalog dan logika terjemahan

- `static/js/i18n/id.js` dan `static/js/i18n/en.js` memuat 55 key yang sama, dengan placeholder yang sama persis.
- `static/js/i18n/index.js` menjadi satu pintu: `CATALOGS`, `setLocale`, `getLocale`, `hasKey`, `t`, dan `tCount`. Locale awal adalah `id`.
- `static/js/ui/logic/i18n-logic.js` memuat aturan DOM-free: `normalizeLocale`, `localeFromNavigator`, `resolveLocale`, `interpolate`, `pluralKey`, dan `lookup`.
- Urutan fallback adalah locale aktif, lalu Indonesia, lalu key itu sendiri. Placeholder yang tidak menerima nilai dibiarkan apa adanya, bukan dihapus atau diisi teks buatan.
- `scripts/check-i18n.mjs` kini menjalankan pemeriksaan nyata, bukan SKIP. Pemeriksaan mencakup kesamaan key, kesamaan placeholder, dan key ganda di sumber katalog. `scripts/allow-duplicates.json` berisi objek kosong karena tidak ada pengecualian teknik.
- Key katalog mencakup label rute, label pendek, kontrol bahasa, teks umum, galat umum, dan kode domain yang disebut PRD. Migrasi literal UI ke key-key ini tetap menjadi Fase 5.

### 2. Bootstrap locale dan pemilih bahasa

- Skrip kecil di `static/index.html` menetapkan `lang` dan `data-locale` sebelum halaman digambar. `localStorage['zhaamon-locale']` mengalahkan `navigator.language`; awalan `id` memilih Indonesia, selain itu Inggris.
- `static/js/locale.js` menyediakan `currentLocale`, `applyLocale`, `initLocale`, `toggleLocale`, dan `syncLocaleControl`. Akses `document`, `navigator`, dan `localStorage` hanya ada di dalam fungsi supaya modul aman diimpor di Node.
- Tombol topbar `#locale-toggle` memakai ikon `#i-globe` yang sudah ada, menampilkan `ID` atau `EN` dari katalog, dan memiliki `aria-label` serta `title` dari katalog.
- Sheet "Semua menu" menambah dua tombol `data-locale` dengan `aria-pressed`. Keduanya menutup sheet lalu mengirim `zhaamon:locale-change` dengan detail `id` atau `en`.
- `app.js` memanggil `initLocale()` sebelum membangun navigasi, memasang listener tombol topbar, dan mendengarkan event locale dari sheet. `components/navigation.js` tidak mengimpor `locale.js`, sehingga tidak ada siklus impor.
- `routes.js` tetap menjadi satu-satunya registry. Entri rute kini punya `labelKey`, dan empat entri dengan label pendek punya `shortKey`. Field `label` dan `short` lama tetap ada sebagai fallback.

### 3. Formatter sadar locale

- `rupiah(n, locale)` memakai `Intl.NumberFormat` untuk `id-ID` dan `en-US` dengan mata uang IDR tanpa desimal. Tanpa argumen, formatter membaca locale aktif dari katalog.
- `waktuLengkap` dan `jamTanggal` memakai nama bulan Indonesia atau Inggris sesuai locale. Format tetap `DD Mon YYYY HH:MM:SS`.
- Parser RouterOS lama masih diterima. `tanggalHari()` tetap `YYYY-MM-DD`, dan header CSV tidak berubah.

### 4. Kontrak API backend

- `AppError` mendapat varian `Localized` melalui `with_i18n(key, params)`. Status, kode, pesan, hint, dan `is_retryable` didelegasikan ke error dalam, sehingga perilama lama tidak berubah. `with_context` tetap mempertahankan tag.
- Respons galat tetap memuat `error`, `code`, dan opsional `hint`, lalu menambah `i18n: { key, params }`. Error tanpa tag memakai kunci default berdasarkan kode lama, misalnya `error.not_found`.
- `QueueIssue` mendapat field opsional `i18n` untuk empat kode monitor queue. `title` dan `detail` lama tidak diubah, dan field baru tidak dikirim bila kosong.
- Konflik binding bermakna beberapa queue kini memakai kunci `binding.multiple_queues`. Kegagalan sebagian voucher menyimpan `i18n` pada `VoucherFailure` di samping `message` lama.
- `tests/api_contract.rs` memakai `tower::ServiceExt::oneshot` tanpa `AppState` dan tanpa jaringan. Test membuktikan field lama tetap ada saat `i18n` ditambahkan.

### 5. Klien API

- `api.js` menyalin `i18n` dari body galat ke `err.i18n` tanpa menimpa `err.message`, `err.code`, atau `err.hint`. Metadata yang rusak diabaikan.
- `errText` memakai `t(key, params)` bila hasilnya berbeda dari key, lalu jatuh ke pesan lama, lalu ke `error.unknown`. Semua akses dibungkus `try` supaya metadata rusak tidak pernah mengganggu tampilan galat.
- `errHint` tetap memakai hint lama. `GET`, `POST`, `DEL`, dan perilaku jaringan tidak berubah.

## Test

`npm test` menjalankan 70 test:

| File | Jumlah | Cakupan |
| --- | ---: | --- |
| `scripts/check-i18n.test.mjs` | 7 | placeholder, kesamaan katalog, deteksi key ganda dan pengecualian |
| `scripts/format.test.mjs` | 9 | waktu RouterOS dan ISO, memori, ISO tetap, rupiah dua locale, bulan dua locale |
| `static/js/api.test.js` | 8 | `i18n.key`, params, fallback berlapis, metadata rusak, hint lama |
| `static/js/i18n/index.test.js` | 6 | locale awal, katalog aktif, fallback ke id lalu key, interpolasi, `tCount`, `hasKey` |
| `static/js/i18n/catalog.test.js` | 3 | key sama, placeholder sama, tanpa key ganda |
| `static/js/locale.test.js` | 5 | dataset, dokumen, storage, kontrol, deteksi navigator |
| `static/js/routes.test.js` | 5 | rute unik, bottom nav, grup, hash, `labelKey` unik |
| `static/js/ui/logic/i18n-logic.test.js` | 6 | normalisasi, navigator, resolve, interpolasi, plural, lookup |
| Test logika dan komponen dari Fase 3 | 21 | koleksi, field, navigasi, state koleksi, tetap hijau |

`cargo test` menjalankan 107 test unit dan 3 test integrasi `tests/api_contract.rs`. Dua test router nyata tetap ignored. Test lama yang memeriksa substring Bahasa Indonesia tetap hijau karena pesan backend tidak diubah.

## Hasil pemeriksaan

| Perintah | Hasil |
| --- | --- |
| `cargo fmt --check` | PASS, exit 0 |
| `cargo test` | PASS, 107 unit lulus, 3 integrasi lulus, 0 gagal, 2 ignored |
| `cargo clippy --all-targets` | PASS, tanpa warning |
| `npm test` | PASS, 70 lulus, 0 gagal |
| `npm run check:assets` | PASS, 47 modul produksi terdaftar di `js_modul!` |
| `npm run check:i18n` | PASS, 55 key `id` dan 55 key `en` sejajar |
| `npm run check:size` | PASS, semua file `.rs` maksimal 400 baris |

`git diff --check` tidak menemukan masalah whitespace. Pemeriksaan ASCII pada berkas baru tidak menemukan karakter di luar rentang ASCII. `git diff` untuk baris yang ditambahkan juga dibersihkan dari karakter non-ASCII.

## Keyboard, tema, dan responsif

| Area | Bukti |
| --- | --- |
| Tombol topbar | Elemen `button type="button"` dengan `aria-label` dan `title` dari katalog. Bisa Tab dan Enter. |
| Tombol sheet | `aria-pressed` bernilai `true` hanya pada locale aktif. Memakai kelas `nav-item` yang sudah ada. |
| Fokus | Memakai `:focus-visible` yang sudah ada di `app.css`. Tidak ada aturan fokus baru. |
| Escape | `app.js` menutup navigasi pada Escape, jalur lama tidak diubah. |
| Target sentuh | `#locale-toggle` memakai `.icon-btn`, yang menjadi 44 px melalui `var(--tap)` pada layar di bawah 860 px. |
| Kepadatan 360 px | Aturan `.topbar-actions { gap: 4px }` dan `.router-pick { max-width: 40vw }` sudah ada. Tombol bahasa hanya menambah `gap: 4px` internal dan `font-size: 0.72rem`. |
| Dua tema | Tombol memakai `var(--surface)`, `var(--border)`, dan `var(--text)`. Tidak ada token warna, radius, atau bayangan baru. |
| Terjemahan langsung | Locale aktif disimpan di dokumen dan katalog, lalu navigasi dan rute dibangun ulang tanpa reload. |

Verifikasi dilakukan dengan test DOM-free dan pemeriksaan struktur CSS. Tidak ada screenshot karena aturan repo melarang aset baru. Belum ada uji klik perangkat pada Fase 4; daftar klik manual disiapkan di `docs/quality/click-through.md` pada Fase 5.

## Batas fase ini

- Mayoritas literal UI di halaman masih Bahasa Indonesia. Itu disengaja dan dipindah secara bertahap pada Fase 5.
- `vouchers-bulk` memiliki `short: 'Massal'` lama tanpa `shortKey` karena katalog hanya menyediakan empat label pendek sesuai kontrak Fase 4.
- Beberapa kode pesan backend baru belum dipetakan ke jalur galat tertentu. Lanjutan kontrak dan string Kotlin ada di Fase 6.
- Tidak ada perubahan format mesin. `tanggalHari()` dan header CSV tetap sesuai format yang sudah ada.

## Delivery Gate Fase 4: PASS

- Teks dan komentar baru memakai ASCII. Tidak ada em dash maupun en dash pada baris baru. Karakter non-ASCII pada baris lama yang tidak disentuh tidak dihitung.
- Tidak ada aset, ikon, warna, radius, atau bayangan baru. Satu-satunya perubahan CSS mengatur jarak dan ukuran teks di dalam tombol yang sudah ada.
- Tidak ada klaim buatan. Jumlah key, jumlah test, jumlah modul, dan hasil perintah di atas berasal dari berkas dan eksekusi nyata.
- Semua kontrol yang disentuh masih berfungsi: tombol topbar, dua tombol sheet, fallback terjemahan, formatter, dan penanganan galat memiliki test atau jalur kode yang diperiksa.
- Kompatibilitas backend terjaga. Field `error`, `code`, `hint`, `title`, dan `detail` tidak dihapus; `i18n` hanya ditambahkan.
- Test lama yang memeriksa substring Bahasa Indonesia tetap hijau. Perubahan tekstualnya dijadwalkan Fase 6.
- Bukti fase sebelumnya tidak dihapus. Status utama diperbarui di `AGENTS.md`.
