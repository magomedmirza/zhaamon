# Dokumen Domain

Bagaimana skill engineering harus mengonsumsi dokumentasi domain repo ini saat menjelajahi codebase.

## Sebelum menjelajah, baca ini

- **`GLOSSARY.md`** di root repo, atau
- **`GLOSSARY-MAP.md`** di root repo jika ada: file ini menunjuk satu `GLOSSARY.md` per konteks. Baca setiap file yang relevan dengan topik.
- **`docs/adr/`**: baca ADR yang menyentuh area yang akan dikerjakan. Di repo multi-konteks, cek juga `src/<context>/docs/adr/` untuk keputusan khusus konteks.

Jika file-file ini tidak ada, **lanjut diam-diam**. Jangan tandai ketiadaannya; jangan sarankan membuatnya di awal. Skill `/domain-modeling` (dicapai lewat `/grill-with-docs` dan `/improve-codebase-architecture`) membuatnya secara lazy saat istilah atau keputusan benar-benar diselesaikan.

## Struktur file

Repo konteks tunggal (hampir semua repo):

```
/
|-- GLOSSARY.md
|-- docs/adr/
|   |-- 0001-event-sourced-orders.md
|   `-- 0002-postgres-for-write-model.md
`-- src/
```

Repo multi-konteks (adanya `GLOSSARY-MAP.md` di root):

```
/
|-- GLOSSARY-MAP.md
|-- docs/adr/                          <- keputusan seluruh sistem
`-- src/
    |-- ordering/
    |   |-- GLOSSARY.md
    |   `-- docs/adr/                  <- keputusan khusus konteks
    `-- billing/
        |-- GLOSSARY.md
        `-- docs/adr/
```

## Gunakan kosakata glossary

Saat output menyebut konsep domain (di judul issue, proposal refactor, hipotesis, nama test), gunakan istilah seperti yang didefinisikan di `GLOSSARY.md`. Jangan bergeser ke sinonim yang secara eksplisit dihindari glossary.

Jika konsep yang dibutuhkan belum ada di glossary, itu sinyal: entah Anda menciptakan bahasa yang tidak dipakai proyek (pertimbangkan ulang) atau ada celah nyata (catat untuk `/domain-modeling`).

## Tandai konflik ADR

Jika output bertentangan dengan ADR yang ada, ungkapkan secara eksplisit daripada menimpanya diam-diam:

> _Bertentangan dengan ADR-0007 (event-sourced orders), tetapi layak dibuka kembali karena..._
