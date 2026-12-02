# DESIGN: panel operasi ZhaaMon Lite

Dial: ENERGY 2 / RHYTHM 2 / MOTION 1.

Panel ini dipakai operator hotspot MikroTik untuk membaca status router, mengelola akun dan mencetak voucher di HP maupun desktop.

## Arah visual

| Peran | Terang | Gelap |
| --- | --- | --- |
| Latar | #F5F0E8 | #171717 |
| Permukaan | #FFFFFF | #242424 |
| Teks dan garis luar | #171717 | #F5F0E8 |
| Teks pendukung | #686868 | #B0B0B0 |
| Aksi primer dan menu aktif | #FF7959 | #FF7959 |
| Status sehat | #A8E6CF | #A8E6CF |
| Perhatian dan aksi destruktif | #902E19 | #FF5B47 |

- Tujuan aktif dan aksi utama memakai oranye kemerahan #FF7959 pada kedua tema. Teks di atas isian aksen selalu gelap.
- Permukaan utama memakai garis 2 px, radius 4 px dan bayangan padat 3 px. Dropdown dan dialog memakai bayangan 5 px. Di sidebar, warna isian dan teks tebal menandai rute aktif, dengan garis 2 px dan bayangan padat 3 px pada item aktif. Item lain tetap rata agar daftar mudah dipindai. Satu garis memisahkan drawer dari halaman.
- Font sistem mendukung dua bahasa tanpa unduhan. Judul halaman tebal dan angka tabular membedakan ringkasan dari data rinci. Monospace dipakai untuk kode, log dan alamat.
- Label dan angka statistik disusun dalam satu kelompok. Jarak memisahkan kelompok data, sementara garis tipis memisahkan baris.
- Gerak terbatas pada umpan balik kontrol dan buka tutup navigasi. Preferensi pengurangan gerak dihormati.
- Tema tersimpan di `zhaamon-theme`. Skrip sebelum stylesheet memakai preferensi tersimpan atau preferensi sistem saat kunjungan pertama.
- Token layar berada di `static/app.css`. Hasil cetak memakai kertas putih dan tinta gelap pada kedua tema.

### Logo

Logo memakai emblem neo-brutalism dari master SVG di `assets/brand/`. Bentuknya emblem Z geometris dengan frame, bayangan padat, dan sudut oranye. Tidak ada gradien atau animasi. Siluet yang sama dipakai pada kedua varian supaya dikenali di tema mana pun.

| Varian | Sumber | Latar | Warna utama |
| --- | --- | --- | --- |
| Gelap | `assets/brand/logo.png` | transparan | `#242424`, `#FFDF5D`, `#FF7959`, `#F5F0E8`, `#171717` |
| Terang | `assets/brand/logo-light.png` | transparan | `#FFFFFF`, `#FFDF5D`, `#FF7959`, `#171717` |

Ikon Android tetap di-generate dari varian gelap di atas latar `#01080E`. Turunan web, favicon, ikon PWA, dan logo header dihasilkan oleh `scripts/gen-icons.sh`. Skrip memotong ruang kosong di sekitar emblem untuk logo header. Logo tampil 48 px di desktop, 46 px pada layar sampai 859 px, 44 px pada layar sampai 480 px, dan 112 px di halaman Tentang (84 px di layar sempit).

### Ikon antarmuka

Satu-satunya pustaka ikon adalah Lucide (ISC) lewat paket `lucide-static` 1.84.0. Skrip `scripts/icons.mjs` menyusun sprite di `static/index.html` dari paket itu, jadi aplikasi tidak memuat CDN, bundler, atau permintaan jaringan saat dipakai.

| Aturan | Nilai |
| --- | --- |
| Gaya | Outline, satu pustaka, tanpa emoji |
| Lebar garis | `stroke-width="2"` |
| Warna | `stroke="currentColor"`, mengikuti token tema |
| Ikon default dan tombol | 16 px |
| Tombol ikon saja dan notifikasi | 18 px |
| Sidebar dan navigasi bawah | 20 px |

ID sprite lama (`#i-nama`) dipertahankan supaya pemanggil lama tetap bekerja. Ikon yang tidak dipakai tidak disimpan di sprite. `npm run icons:build` menyusun ulang sprite dan `npm run check:icons` memverifikasi hasilnya.

## Tata letak

Layout bukan versi desktop yang diperkecil. State berikut didefinisikan oleh lebar konten, bukan oleh daftar perangkat.

| State | Rentang | Perilaku | Sumber |
| --- | --- | --- | --- |
| Desktop | `>= 860px` | Sidebar menempel 264 px, topbar 60 px, judul halaman tampil, bottom nav disembunyikan, konten `28px 32px 64px` | `app.css` |
| HP dan tablet sempit | `480px` sampai `859px` | Sidebar disembunyikan, navigasi memakai bottom nav dan sheet "Semua menu", judul halaman disembunyikan, kontrol sentuh 44 px, konten menyisihkan 72 px plus safe area, tabel 0.82 rem | `app.css` |
| HP sempit | `< 480px` | Teks merek disembunyikan, topbar memakai safe area, toolbar boleh membungkus penuh, kartu 14 px, tabel 0.8 rem | `app.css` |
| Lanskap HP | `<= 859px` dan landscape | Topbar minimal 48 px, item nav 44 px, tabel 0.7 rem, bottom padding 64 px | `app.css` |

Breakpoints internal konten yang sudah ada: 480, 520, 559, 640, 641, dan 720 px. Breakpoints itu mengatur grid data, kartu, sheet, dan input. Sebelum diubah, catat dulu elemen yang rusak pada lebar tersebut.

Aturan overflow:

- `body` sudah memakai `overflow-x: clip` (`app.css`). Ini bukan izin untuk konten yang terlalu lebar.
- Tabel boleh berada di dalam wadah gulir sendiri, tetapi halaman tidak boleh bergulir ke samping.
- Anak grid memakai `minmax(0, 1fr)` atau `min-width: 0` supaya bisa menyusut.
- Bottom nav tidak boleh menutupi item terakhir. Cadangan bawah 72 px plus safe area wajib dipertahankan (`app.css`).
- Pengujian memakai lebar 360, 390, 420, 520, 640, 720, 860, 1024, dan 1440 px, pada dua tema dan zoom 200 persen.

## Kontrak komponen

| Komponen | Kelas dan elemen yang dipakai | Aturan |
| --- | --- | --- |
| Shell | `.topbar`, `.layout`, `.sidebar`, `.bottomnav`, `.backdrop` | Satu struktur di `index.html`. Navigasi dibangun dari satu registry rute. |
| Tombol | `.btn`, `.btn.ghost`, `.btn.outline`, `.btn.danger`, `.btn.icon-only`, `.icon-btn` | `button.js` hanya memilih varian yang sudah ada. Setiap tombol punya aksi nyata. Ikon only wajib punya `aria-label`. |
| Navigasi | `.nav-group`, `.nav-item`, `.nav-sub`, `.sheet-grid` | Grup satu item tampil sebagai item biasa. Item aktif memakai `aria-current="page"`. Tidak ada daftar menu kedua. |
| Field | `.field`, `.field-head`, `.hint`, `.field-note` | Label tampil, placeholder bukan pengganti label. Error memakai `role="alert"`. |
| Koleksi | `.toolbar`, `.table-wrap`, `.card-list` | Pencarian, sort, dan pagination menjadi milik `collection.js`. Tabel dan kartu hanya menggambar. |
| Badge status | `.pill`, `.pill.on`, `.pill.off`, `.pill.warn`, `.pill.info` | Status punya teks dan bentuk, bukan warna saja. |
| Toast | `.toast-wrap`, `.toast.ok`, `.toast.err`, `.toast.info` | `role="status"`, `aria-live="polite"`. Pesan memakai katalog atau kode backend. |
| Dialog | `<dialog class="modal">`, `.modal-card`, `.modal-head`, `.modal-body`, `.modal-foot` | Tutup dengan Escape, fokus masuk ke dialog, tombol tutup punya nama aksesibel. |
| Keadaan data | `stateBlock` | Kosong, memuat, dan error memakai satu tampilan. Setiap layar data memilikinya. |

Selama migrasi, modul lama boleh menjadi re-export ke modul baru. Re-export dihapus di akhir fase 4 PRD.

## Pemilih bahasa

Arah ini memakai aset yang sudah ada, sehingga tidak ada permintaan aset baru.

Topbar:

- Satu tombol di dalam `.topbar-actions`, setelah tombol tema (`index.html`).
- Memakai ikon `#i-globe` yang sudah ada di sprite (`index.html`).
- Menampilkan kode aktif, `ID` atau `EN`, sebagai `textContent` dari katalog. Kode bukan teks terjemahan.
- Klik mengganti bahasa dan merender ulang rute aktif tanpa reload.
- `aria-label` berasal dari katalog, misalnya `Ganti bahasa, saat ini Indonesia` dan `Change language, currently English`.
- Memakai `.icon-btn` dengan lebar 52 px agar ikon globe dan kode tidak sesak. Tombol tema tetap 44 px (`app.css`).
- Fokus memakai `:focus-visible` yang sudah ada (`app.css`).

Pemilih router:

- Memakai panel kustom `.router-menu` dengan `role="listbox"` dan tombol pemicu `.router-trigger`.
- `<select id="router-picker">` tetap ada tetapi tersembunyi sebagai kontrak data dan event `change`.
- Panel memakai token yang sudah ada. Tidak ada warna, radius, atau bayangan baru.

Sheet "Semua menu":

- Dua tombol bersebelahan di `.sheet-grid`, memakai gaya `.nav-item` (`app.css`).
- Keduanya memakai `aria-pressed`, bahasa aktif bernilai `true`.
- Keduanya melakukan hal yang sama dengan tombol topbar.

Kepadatan topbar pada 360 px:

- Elemen tetap: tombol menu 44 px, logo 30 px, pemilih router maksimal 40vw atau 144 px, tombol tema 44 px, chip bahasa 52 px, gap 4 px, padding 10 px tiap sisi.
- Total perkiraan 350 px dari 360 px. Ini harus diverifikasi dengan pengukuran nyata, bukan perkiraan.
- Bila terjadi overflow, penyesuaian yang diizinkan adalah menurunkan `max-width` pemilih router pada `app.css` dari 40vw ke 32vw. Tidak ada elemen yang disembunyikan.

Dilarang: bendera, pilihan dropdown panjang, warna latar baru, animasi bergulir, atau tombol yang hanya membuka pengaturan tanpa mengganti bahasa.

## Copy antarmuka

- Bahasa Indonesia dan Inggris memakai kalimat pendek, huruf awal kapital, tanpa tanda seru.
- Tidak memakai em dash. Daftar memakai koma atau titik.
- Label tombol memakai kata kerja: Buat, Simpan, Hapus, Muat ulang, Tutup.
- Pesan error menyebut masalah dan tindakan yang bisa dilakukan.
- Keadaan kosong menjelaskan apa yang belum ada dan apa yang bisa dilakukan.
- Tidak ada statistik, testimoni, atau fitur yang belum ada. Konten harus berasal dari data nyata atau diberi label placeholder yang jujur.
- Teks terjemahan masuk lewat `textContent`. Katalog tidak boleh mengandung HTML.

## Aksesibilitas

- Semua kontrol bisa dicapai dan dijalankan dengan Tab, Enter, atau Space.
- Dialog tertutup dengan Escape.
- Fokus terlihat. Outline bawaan tidak dihapus tanpa pengganti.
- Target sentuh minimal 44 x 44 px dengan jarak antar target.
- `skip-link` tetap ada dan berfungsi (`index.html`, `app.css`).
- Safe area atas, bawah, kiri, dan kanan tetap dihormati.
- `prefers-reduced-motion` tetap dihormati.
- Kedua tema harus lolos kontras. Alat kontras MCP dipakai sebelum ada pasangan warna baru, dan hasilnya dicatat.
- Diagram warna tidak dipakai sebagai satu-satunya penanda status.

## Delivery Gate khusus UI

Sebelum fase mana pun dinyatakan selesai, laporkan hasil ini sebagai PASS atau FAIL dengan bukti:

- R-24 PASS: semua item navigasi menuju rute yang benar-benar terdaftar di `routes.js`.
- R-25 PASS: kontras dua tema diuji. Tidak ada pasangan warna baru yang belum diuji.
- R-26 PASS: semua tombol, termasuk pemilih bahasa, mengubah state atau membuka dialog yang bisa ditutup.
- R-27 PASS: setiap layar data punya keadaan kosong, memuat, dan error.
- R-32 PASS: keyboard dan fokus diuji, termasuk dialog dan drawer.
- R-34 PASS: tema terang dan gelap sama-sama berfungsi setelah ganti bahasa.
- R-35 PASS: daftar klik per rute dicatat di `docs/quality/click-through.md`.
- R-37 PASS: dokumen ini menjadi arah, dan dial dinyatakan eksplisit.
- R-39 PASS: elemen memakai tag dan peran yang sesuai, bukan `div` yang berpura-pura jadi tombol.
- Layoutmobile PASS: tidak ada overflow horizontal pada sembilan lebar yang tercantum di bagian tata letak.

## Keputusan pemilik

| Nomor | Pertanyaan | Arah saat ini |
| --- | --- | --- |
| 1 | Dial sudah dipilih pemilik | ENERGY 2 / RHYTHM 2 / MOTION 1, energi naik satu tingkat dari hasil ekstraksi |
| 2 | Tombol bahasa memakai kode ID dan EN di topbar | Disetujui, satu tombol dengan ikon globe dan kode aktif |
| 3 | Identitas visual | Palet Neo-Brutalism untuk UI, aset logo yang ada tetap dipakai |
| 4 | Warna primary dan tampilan sidebar | Disetujui 2026-11-30: oranye kemerahan #FF7959 di kedua tema, item sidebar aktif memakai garis 2 px dan bayangan padat 3 px |

Keempat pertanyaan sudah dijawab pemilik pada 2026-11-30. R-37 tertutup. Perubahan arah berikutnya memerlukan revisi dokumen ini.
