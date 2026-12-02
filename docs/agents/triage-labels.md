# Label Triage

Skill berbicara dalam lima peran triage kanonik. File ini memetakan peran tersebut ke string label yang benar-benar dipakai di tracker issue repo ini.

| Label di mattpocock/skills | Label di tracker kami | Arti                                     |
| -------------------------- | --------------------- | ---------------------------------------- |
| `needs-triage`             | `needs-triage`        | Maintainer perlu mengevaluasi issue ini  |
| `needs-info`               | `needs-info`          | Menunggu pelapor memberi informasi tambahan |
| `ready-for-agent`          | `ready-for-agent`     | Sudah spesifik, siap untuk agen AFK      |
| `ready-for-human`          | `ready-for-human`     | Butuh implementasi manusia               |
| `wontfix`                  | `wontfix`             | Tidak akan ditindaklanjuti               |

Ketika sebuah skill menyebut sebuah peran (misalnya "pasang label triage siap-AFK"), gunakan string label yang sesuai dari tabel ini.

Buat label yang belum ada sekali dengan `tea --repo zha/ZhaaMon labels create --name "<label>" --color "#rrggbb" --description "..."`, dan cek kumpulan saat ini dengan `tea --repo zha/ZhaaMon labels list`.
