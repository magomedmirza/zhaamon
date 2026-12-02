# Bukti sistem ikon frontend

Tanggal: 2026-11-30. Lingkup: frontend saja, tidak ada perubahan Rust atau Android.

Catatan 2026-12-02: 36 langkah klik sudah dijalankan dan dicatat di
`docs/quality/click-through.md`. Pernyataan gate FAIL di dokumen ini adalah
catatan tanggal dokumen; status terbaru ada di `docs/quality/final-gate.md`.

## Baseline

- `static/index.html` memakai sprite SVG buatan sendiri dengan 46 `<symbol>`.
- Setiap symbol memakai `stroke-width="1.8"`, jadi tidak sesuai dengan lebar garis 2 px yang diminta.
- Ukuran ikon tersebar di 0.8rem sampai 1.8rem tanpa token bersama. Contoh: `th.sortable .icon` 0.8rem, `.nav-item .icon` 1.05rem, `.btn .icon` 1.05rem, `.bn-item .icon` 1.3rem.
- `routes.js` memakai 17 nama ikon, dan halaman memanggil `icon()`, `withIcon()`, `iconBtn()`, `statCard()`, `emptyState()`, `card()`, dan `toast()` dengan nama ikon.
- `pages/routers.js` memanggil `withIcon('play', ...)` tetapi sprite tidak punya `#i-play`, sehingga tombol "Coba demo" tidak punya gambar.
- Delapan symbol tidak dipakai: `home`, `user`, `phone`, `money`, `chart`, `power`, `key`, `search`.
- Tidak ada pustaka ikon luar, tidak ada emoji sebagai ikon antarmuka, dan tidak ada ikon dari font.

## Perubahan

1. Menambahkan `lucide-static` 1.84.0 (ISC) sebagai devDependency. Paket ini hanya dipakai saat generate. Aplikasi tidak memuat paket, CDN, atau jaringan saat dijalankan.
2. Menambahkan `scripts/icons.mjs` dengan daftar petakan nama sprite ke nama ikon Lucide. Skrip mengambil bentuk SVG dari `node_modules/lucide-static/icons/`, lalu menulis ulang isi antara penanda `<!-- icons:start -->` dan `<!-- icons:end -->` di `static/index.html`.
3. Sprite sekarang berisi 39 ikon Lucide. Semua memakai `viewBox="0 0 24 24"`, `fill="none"`, `stroke="currentColor"`, `stroke-width="2"`, `stroke-linecap="round"`, dan `stroke-linejoin="round"`.
4. ID sprite lama dipertahankan supaya `icon(name)`, `withIcon(name)`, dan `<use href="#i-nama">` tidak berubah. Nama internal yang dipetakan: `alert` ke `triangle-alert`, `dashboard` ke `layout-dashboard`, `device` ke `smartphone`, `log` ke `file-text`, `more` ke `ellipsis`, `refresh` ke `refresh-cw`, `share` ke `share-2`, `sliders` ke `sliders-horizontal`, `sort` ke `arrow-up-down`, `stop` ke `square`, dan `trash` ke `trash-2`.
5. Ikon `play` ditambahkan sehingga tombol "Coba demo" punya gambar. Delapan ikon yang tidak dipakai dihapus dari sprite.
6. `static/app.css` memakai tiga token ukuran: `--icon` 16 px, `--icon-lg` 18 px, `--icon-nav` 20 px. Semua aturan `.icon` memakai token itu. Ikon keadaan kosong memakai 2rem (32 px) sebagai skala yang disengaja, bukan ikon tombol atau navigasi.
7. `scripts/icons.mjs --check` menolak ikon tanpa `stroke-width="2"` atau `stroke="currentColor"`, ID ganda, nama yang dipakai tetapi tidak terdaftar, ikon terdaftar yang tidak dipakai, emoji di berkas JS atau HTML di bawah `static/`, dan aturan `.icon` yang memakai ukuran selain token (kecuali `.state .icon`).
8. Menambahkan `THIRD_PARTY_NOTICES.md` berisi lisensi ISC Lucide dan MIT Feather untuk bentuk turunan yang dipakai.

Ukuran setelah perubahan:

| Tempat | Aturan | Ukuran |
| --- | --- | --- |
| Default dan isi kartu | `.icon`, `.card-title .icon` | 16 px |
| Tombol teks | `.btn .icon` | 16 px |
| Tombol ikon saja dan bilah atas | `.icon-btn .icon`, `.btn.icon-only .icon` | 18 px |
| Notifikasi dan statistik | `.toast .icon`, `.stat-ico .icon` | 18 px |
| Sidebar dan navigasi bawah | `.nav-item .icon`, `.bn-item .icon` | 20 px |
| Keadaan kosong | `.state .icon` | 32 px |

## Hasil pemeriksaan

| Perintah | Hasil |
| --- | --- |
| `npm run icons:build` | PASS, 39 ikon ditulis |
| `npm run check:icons` | PASS, sprite cocok dengan Lucide, tanpa emoji |
| `npm test` | PASS, 84 test |
| `npm run check` | PASS, assets, i18n, size, icons |
| `cargo fmt --check` | PASS |
| `cargo test` | PASS |
| `cargo clippy --all-targets` | PASS |
| `git diff --check` | PASS |

Pemeriksaan tambahan dengan `grep` pada `static/index.html`:

- 39 `<symbol>`, tidak ada ID ganda.
- 39 dari 39 symbol memuat `stroke-width="2"` dan `stroke="currentColor"`.
- 0 kemunculan `stroke-width="1.8"`.
- 0 emoji pada `static/**/*.js` dan `static/index.html`.
- 0 referensi ke `#i-home`, `#i-user`, `#i-phone`, `#i-money`, `#i-chart`, `#i-power`, `#i-key`, dan `#i-search`.
- 1 pemakaian ikon `play` pada tombol demo router lewat `withIcon('play', ...)`, yang sebelumnya tidak memiliki symbol.

## Tema

Warna ikon berasal dari `currentColor`, jadi mengikuti `color` induk yang memakai token tema. Variabel `--text`, `--text-muted`, `--on-primary`, `--success`, `--danger`, `--info`, dan `--warning` sudah berbeda antara terang dan gelap di `app.css`. Tidak ada warna ikon hardcode baru dan tidak ada aturan khusus per tema untuk sprite.

## Gate

- `index.html` dan `app.css` masuk ke binary Rust lewat `include_str!`. Sebelum distribusi APK, jalankan `./scripts/build-android.sh` lalu `assembleRelease` dengan JDK 17. Build APK belum dijalankan pada sesi ini.
- Sistem ikon: PASS untuk pemeriksaan otomatis di atas.
- Delivery Gate keseluruhan: FAIL. 36 langkah di `docs/quality/click-through.md` masih BELUM, termasuk pemeriksaan visual manual pada dua tema. Tidak ada klaim lulus klik manual di dokumen ini.
