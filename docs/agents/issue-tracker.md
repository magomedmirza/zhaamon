# Issue tracker: Codeberg

Issue dan spec untuk repo ini berada sebagai issue Codeberg di `zha/ZhaaMon`. Gunakan CLI `tea` untuk semua operasi.

## Persiapan

- Login sekali: `tea login add --name codeberg --url codeberg.org --token <TOKEN>`. Buat token di Codeberg lewat Settings > Applications dengan scope baca/tulis issue.
- Jadikan default: `tea login default codeberg`.
- Pastikan CLI mengenali repo: `tea --repo zha/ZhaaMon issues list --limit 1`. `origin` lokal memakai alias SSH `codeberg.org-zha`, yang tidak bisa dipetakan `tea` ke login `codeberg.org`, jadi sertakan `--repo zha/ZhaaMon` atau `--login codeberg` saat sebuah perintah tidak bisa menemukan repo.

`tea` diarsipkan di upstream pada 2026-10-29 dan `gt` (gitea.com/gitea/cli) menjadi penerusnya. Perintah di bawah menargetkan `tea` 0.11+ dan tetap menjadi konvensi repo ini sampai setup dimigrasikan.

## Konvensi

Sertakan `--repo zha/ZhaaMon` pada perintah mana pun jika `tea` tidak bisa menyimpulkan repo dari `origin`.

- **Buat issue**: `tea issues create --title "..." --description "..."`. Untuk body multi-baris, tulis body ke file lalu berikan `--description-file <path>`. Label harus ada sebelum bisa dipakai; `tea issues edit --add-labels` mengabaikan label yang tidak dikenal tanpa error.
- **Baca issue**: `tea issue <number> --comments`.
- **Daftar issue**: `tea issues list --state open --output json --fields index,title,body,labels,assignees`, dengan filter `--labels`, `--state`, `--keyword`, dan `--assignee` sesuai kebutuhan.
- **Komentar**: `tea comment <number> "..."`.
- **Pasang / lepas label**: `tea issues edit <number> --add-labels "..."` / `--remove-labels "..."`.
- **Assign**: `tea issues edit <number> --add-assignees <username>` (dapatkan username dengan `tea whoami`).
- **Tutup**: tulis penjelasan dengan `tea comment <number> "..."`, lalu `tea issues close <number>`.
- **Jalan alternatif**: `tea api` membungkus API Forgejo, misalnya `tea api -X POST repos/{owner}/{repo}/issues -f title="..." -f body="..."`.
- **Sub-issue**: Codeberg tidak punya sub-issue native. Tulis `Part of #<parent>` di awal body child.
- **Blocking**: Codeberg punya dependency dan blocker issue native (bagian Dependencies di sidebar issue). `tea` tidak punya subperintah khusus, jadi gunakan `tea api repos/{owner}/{repo}/issues/<n>/dependencies` dan `.../blocks`, atau UI web. Pertahankan baris `Blocked by: #<n>, #<n>` di awal body sebagai fallback saat skill perlu membaca status tanpa panggilan API. Sebuah tiket unblocked saat semua blocker-nya closed.

## Pull request sebagai permukaan triage

**PR sebagai permukaan permintaan: tidak.** _(Ubah ke `yes` jika repo ini memperlakukan PR eksternal sebagai permintaan fitur; `/triage` membaca flag ini.)_

Pull request Codeberg terpisah dari issue. Jika diubah ke `yes`, gunakan `tea pulls list`, `tea pulls <number>`, dan `tea pulls review` sebagai ganti perintah issue.

## Saat skill mengatakan "publish to the issue tracker"

Buat issue Codeberg.

## Saat skill mengatakan "fetch the relevant ticket"

Jalankan `tea issue <number> --comments`.

## Operasi wayfinding

- **Map**: satu issue berlabel `wayfinder:map`.
- **Tiket child**: issue dengan `Part of #<map>` di awal dan label `wayfinder:<type>` (`research`/`prototype`/`grilling`/`task`).
- **Blocking**: utamakan tautan dependency/block native Codeberg. Jika perlu baris di body, tulis `Blocked by: #<n>, #<n>` di awal.
- **Frontier**: `tea issues list --state open --output json`, pertahankan issue `wayfinder:*` yang terbuka tanpa assignee dan tanpa blocker terbuka, urut index; yang pertama menang.
- **Klaim**: `tea issues edit <n> --add-assignees <username>`, tulisan pertama sesi.
- **Selesaikan**: `tea comment <n> "<answer>"`, lalu `tea issues close <n>`, lalu tambahkan pointer konteks (ringkasan + tautan) ke Decisions-so-far milik map.
