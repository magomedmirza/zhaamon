# Fase 3: konsolidasi komponen frontend dan logika DOM-free

Tanggal: 2026-11-30

## Baseline

Angka awal diambil dari akhir Fase 2 dan pemeriksaan working tree sebelum perubahan Fase 3.

| Ukuran | Sebelum | Sesudah |
| --- | ---: | ---: |
| Test Rust lulus | 103 | 103 |
| Test Rust ignored | 2 | 2 |
| File JS produksi | 33 | 42 |
| Baris JS produksi | 3.887 | 4.304 |
| File JS test | 2 di `scripts/` | 5 di `scripts/` dan `static/js/` |
| Test JS lulus | 9 | 35 |
| Modul JS terdaftar di `js_modul!` | 33 | 42 |
| File JS produksi terbesar | `users.js`, 330 baris | `components/collection.js`, 199 baris |

Pertambahan 9 modul produksi adalah 3 modul logika, 6 komponen, dan 3 fasade yang menggantikan 3 implementasi lama. Total baris naik karena logika yang sebelumnya tersimpan di tiga file kini dipisah menjadi modul uji, lalu ada lapisan state dan komponen baru. Duplikasi yang dihapus lebih besar dari pertambahan struktur: `nav.js` turun dari 186 menjadi 94 baris, `ui/table.js` dari 173 menjadi 2, `ui/cards.js` dari 174 menjadi 2, dan `ui/list.js` dari 58 menjadi 2.

## Perubahan

### 1. Logika DOM-free

- `static/js/ui/logic/collection-logic.js`: `filterRows`, `sortRows`, `compareRows`, `paginate`, `clampPage`, `viewRows`, `nextSort`, `pageLabel`, `pagePosition`, dan konstanta `HALAMAN_OPSI`. Aturan `perPage = 0` berarti semua baris. Halaman memakai indeks 0 dan dikunci ke halaman terakhir yang masih ada.
- `static/js/ui/logic/field-logic.js`: `rapikanLebar`, `idForField`, `alamatIpValid`, `macValid`, `validasiField`, dan `validasiForm`. `ui/field.js` sekarang mengimpor dan mengekspor ulang `rapikanLebar` sehingga tidak ada salinan aturan kisi.
- `static/js/ui/logic/navigation-logic.js`: `routeById`, `jumlahGrup`, `butuhJudulGrup`, `labelPendek`, `routeFromHash`, dan `routeQuery`.

### 2. Satu state koleksi untuk tabel dan kartu

- `static/js/ui/components/collection.js` menjadi pemilik `rows`, `query`, `sortKey`, `sortDir`, `page`, `perPage`, `status`, dan `error`. Status memakai satu dari `idle`, `loading`, `error`, `empty`, `ready`. Subscriber menerima salinan state, bukan objek dalam.
- `createSearch` adalah satu-satunya pembuat kolom cari. `createPager` adalah satu-satunya pembuat pemilih jumlah baris dan tombol halaman. Keduanya memanggil state koleksi yang sama.
- `components/table.js` menyediakan `makeTable` dan `makeList`. `makeList` memakai toolbar tunggal, tidak membuat pencarian kedua di dalam tabel.
- `components/cards.js` memakai koleksi yang sama. `items()` tetap mengembalikan semua baris tersaring supaya halaman Pengguna tidak berubah kontraknya.
- `ui/table.js`, `ui/cards.js`, dan `ui/list.js` kini fasade dua baris. Seluruh halaman lama tetap memanggil jalur yang sama.

### 3. Tombol dan keadaan halaman

- `components/button.js` menyatukan `button`, `iconButton`, dan `linkButton`.
- `ui/bits.js` mengekspor ulang `iconButton` sebagai `iconBtn`, sehingga pemanggil lama tidak berubah.
- `pages/common.js` membangun `btnTambah` dan `btnCetak` lewat `button`.
- `components/page.js` menyediakan `stateBlock` untuk `loading`, `error`, dan `empty`, serta mengekspor ulang potongan halaman dari `bits.js` tanpa mengubah bentuk DOM.

### 4. Satu registry navigasi

- `routes.js` adalah pemilik `export const ROUTES` dengan 17 entri. `nav.js` tidak lagi mendefinisikan array sendiri dan tidak lagi dipanggil dari `routes.js`.
- `app.js` mendaftarkan array itu sekali saat `boot()` sebelum membangun sidebar dan bottom nav. `registerRoute` dibuat idempoten menurut `id`.
- `components/navigation.js` adalah satu-satunya tempat sidebar, bottom nav, dan sheet "Semua menu" dibangun. Ketiga permukaan memakai `data-route`, sehingga `markNav` di `nav.js` menandai `aria-current="page"` di semua tampilan.
- Tombol grup tetap memakai `aria-expanded` dan `aria-controls`. Aturan grup satu item tetap memakai turunan `butuhJudulGrup`.

### 5. Target sentuh dan aset

- `static/app.css`: `.btn.sm`, `.btn.icon-only`, `.pager select.pager-per`, dan `th.sortable` kini memakai `var(--tap)` atau padding yang setara dengan target 44 px. Tidak ada warna atau ikon baru.
- `src/handlers/basic.rs` mendaftarkan enam modul komponen baru. Tiga modul logika sudah terdaftar pada tahap awal Fase 3.
- `scripts/check-embedded-js.sh` melewati `*.test.js` karena file test berjalan di Node dan tidak dikirim ke APK.
- Tidak ada gambar, font, atau ikon baru. `git status` hanya menampilkan file kode dan dokumen.

## Test DOM-free

`npm test` menjalankan 35 test:

| File | Jumlah | Cakupan |
| --- | ---: | --- |
| `scripts/check-i18n.test.mjs` | 4 | placeholder katalog, tetap hijau dari fase sebelumnya |
| `scripts/format.test.mjs` | 5 | waktu dan memori, tetap hijau dari fase sebelumnya |
| `static/js/routes.test.js` | 4 | 17 rute unik, 4 rute mobile, aturan grup, hash jatuh ke dashboard |
| `static/js/ui/logic/collection-logic.test.js` | 8 | filter, sort teks dan angka, `sortValue`, `perPage = 0`, halaman menyusut, `viewRows`, `nextSort`, data kosong |
| `static/js/ui/logic/field-logic.test.js` | 6 | kisi ganjil, section dan wide, id field, wajib isi, rentang, IP, MAC, `validasiForm` |
| `static/js/ui/logic/navigation-logic.test.js` | 4 | `routeById`, query hash, grup satu item, label pendek |
| `static/js/ui/components/collection.test.js` | 4 | status `idle` sampai `error`, reset halaman, unsubscribe, kunci halaman |

Test koleksi membuktikan salinan state tidak bisa mengubah state asli. Test rute membuktikan sheet dan sidebar memakai array yang sama dengan memeriksa keunikan dan jumlah entri.

## Hasil pemeriksaan

| Perintah | Hasil |
| --- | --- |
| `cargo fmt --check` | PASS, exit 0 |
| `cargo test` | PASS, 103 lulus, 0 gagal, 2 ignored |
| `cargo clippy --all-targets` | PASS, tanpa warning |
| `npm test` | PASS, 35 lulus, 0 gagal |
| `npm run check:assets` | PASS, 42 modul produksi terdaftar di `js_modul!` |
| `npm run check:i18n` | SKIP sesuai PRD, katalog dijadwalkan Fase 4 |
| `npm run check:size` | PASS, semua file `.rs` maksimal 400 baris |

Pemeriksaan tambahan: pencarian `type: 'search'` hanya ada di `components/collection.js`; konstanta ukuran halaman hanya ada di `collection-logic.js`; `export const ROUTES` hanya ada di `routes.js`; `aria-sort` hanya dibuat oleh `components/table.js`. File JS produksi terbesar berisi 199 baris.

## Matriks responsif dan keyboard

| Area | Desktop | Tablet | Ponsel | Keyboard | Bukti di kode |
| --- | --- | --- | --- | --- | --- |
| Sidebar | tampil | tampil | tersembunyi, dibuka tombol nav | tombol dapat difokus, Escape menutup | `components/navigation.js`, `markNav`, `app.js` |
| Bottom nav | tersembunyi | tersembunyi | 4 rute plus "Lainnya" | tombol memakai `type="button"` | `buildBottom`, CSS breakpoint |
| Sheet menu | tersedia lewat tombol | tersedia | tersedia | tombol tutup punya `aria-label` | `openMenuSheet`, `data-route` |
| Tabel | header lengket, bisa disort | sama, wrap sesuai kolom | tetap dalam `table-wrap` | Enter dan Space pada header, `aria-sort`, `tabindex=0`, `preventDefault` | `renderHead` di `components/table.js` |
| Pencarian | toolbar | toolbar | input lebar penuh lewat CSS | `input type="search"` dengan `aria-label` | `createSearch`, media query 720 px |
| Pagination | select dan tombol prev/next | sama | wrap tanpa overflow | tombol dan select dapat difokus | `createPager`, `.pager` flex-wrap |
| Target sentuh | 44 px | 44 px | 44 px | fokus memakai `:focus-visible` | `var(--tap)` di `app.css` |
| Tema | terang dan gelap | terang dan gelap | terang dan gelap | tidak ada perubahan state fokus | variabel CSS lama, tanpa warna baru |

Tidak ada pengambilan screenshot dalam fase ini karena aturan repo melarang aset baru. Bukti sebelum dan sesudah disimpan sebagai perbandingan struktur dan ukuran di bawah, bukan berkas gambar.

## Bukti sebelum dan sesudah

| Aspek | Sebelum | Sesudah |
| --- | --- | --- |
| Pembuat kolom cari | 3 tempat: `table.js`, `cards.js`, `list.js` | 1 tempat: `createSearch` |
| Ukuran halaman | `OPSI_PER_HAL` di `table.js` dan salinan di `cards.js` | `HALAMAN_OPSI` di `collection-logic.js` |
| Pager | dua implementasi tombol dan info | `createPager` dipakai tabel dan kartu |
| Status koleksi | tidak ada, tiap halaman mengatur sendiri | satu state dengan lima status dan error |
| Pembuat tombol | `iconBtn` di `bits.js`, tombol inline, `btnTambah` dan `btnCetak` inline | `components/button.js` |
| Page state | potongan empty, loading, error dipanggil tersebar | `stateBlock` tersedia sebagai jalur bersama |
| Daftar menu | `ROUTES` di `nav.js`, didaftarkan ulang dari `routes.js` | `ROUTES` hanya di `routes.js` |
| Penanda rute aktif | sidebar dan bottom nav saja | sidebar, bottom nav, dan sheet lewat `data-route` |
| Target sentuh | `.btn.sm` 34 px, `.btn.icon-only` 36 px, select pager 34 px | 44 px memakai `var(--tap)` |
| Ukuran `nav.js` | 186 baris | 94 baris |

## Delivery Gate Fase 3: PASS

- Teks dan comment baru memeriksa ASCII. Tidak ada em dash maupun en dash pada file baru. Tanda baca pada file lama yang tidak disentuh tidak dihitung sebagai teks baru.
- Tidak ada aset, warna, atau ikon baru. Perubahan CSS hanya mengganti nilai tinggi kontrol dengan variabel yang sudah ada.
- Tidak ada klaim buatan. Angka di dokumen ini berasal dari perhitungan file dan hasil perintah di atas.
- Kontrol yang disentuh masih berfungsi: filter, sort, pagination, tombol, sheet, dan penanda rute aktif punya test atau jalur kode yang diperiksa.
- Test lama yang memeriksa Bahasa Indonesia tetap hijau. Kontrak `i18n` belum diubah dan menunggu Fase 4.
- Bukti fase sebelumnya tidak dihapus. Status utama diperbarui di `AGENTS.md`.
