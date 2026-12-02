# Aset Brand ZhaaMon

Folder ini menyimpan **sumber asli** aset brand. Semua turunan (ikon Android,
favicon, logo cetak) **di-generate** dari sini dengan
[`scripts/gen-icons.sh`](../../scripts/gen-icons.sh) — jangan mengedit file
turunan secara manual.

## File

| File | Dimensi | Latar | Peran |
|------|---------|-------|-------|
| `logo.svg` | vektor 500x500 | transparan | Master emblem tema gelap |
| `logo-light.svg` | vektor 500x500 | transparan | Master emblem tema terang |
| `logo.png` | 500x500 | transparan (RGBA) | Ikon aplikasi, logo UI tema gelap, logo cetak, monokrom |
| `logo-light.png` | 500x500 | transparan (RGBA) | Logo UI tema terang |
| `logo-dark.png` | 1254x1254 | gelap `#01080E` | Splash screen dan materi promosi |

Logo memakai emblem neo-brutalism. `logo.svg` dan `logo-light.svg` adalah master SVG dengan geometri yang sama; hanya palet yang menyesuaikan tema.
`scripts/gen-icons.sh` merender semua PNG dari SVG dengan `rsvg-convert`,
lalu membuat turunan Android dan web dari PNG tersebut.

## Aturan

1. **Satu geometri.** Kedua SVG adalah master. PNG dirender dari SVG.
2. Jangan mengompres/mengubah ukuran PNG sumber; biarkan skrip yang menurunkan
   ukuran.
3. Ubah geometri di kedua SVG bersamaan. Jangan mengedit PNG turunan secara manual.

## Warna

| Peran | Nilai |
|-------|-------|
| Latar gelap brand (konstanta generator, pojok `logo-dark.png`) | `#01080E` |
| Latar adaptive icon Android | `#01080E` |
| Logo tema terang | `#FFFFFF`, `#FFDF5D`, `#FF7959`, `#171717` |
| Logo tema gelap | `#242424`, `#FFDF5D`, `#FF7959`, `#F5F0E8`, `#171717` |

Warna logo memakai palet neo-brutalism di `DESIGN.md`. Tidak ada token baru.

## Status pemakaian

- [x] Ikon launcher Android (di-generate ke `android/app/src/main/res/`)
- [x] Favicon + apple-touch-icon + ikon web (di-generate ke `static/`, sudah dirutekan server)
- [x] Logo di header UI web, dengan varian gelap dan terang
- [x] Logo di halaman About, dengan varian gelap dan terang
- [ ] Splash screen Android
- [ ] Logo + watermark di template cetak voucher
