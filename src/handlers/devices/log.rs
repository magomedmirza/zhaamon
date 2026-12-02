use axum::{
    extract::{Path, State},
    Json,
};
use serde::Serialize;

use crate::{
    error::AppResult,
    handlers::{demo, helpers::mt_rows},
    mikrotik::Record,
    state::AppState,
};

/// Satu baris log router.
#[derive(Debug, Serialize, Clone)]
pub struct LogRow {
    /// Tanggal `Mon/DD/YYYY` supaya `format.js` memakai format yang sama dengan Dashboard.
    pub date: String,
    pub time: String,
    pub topics: String,
    pub message: String,
}

/// Tahun dari `/system/clock/print` (mis. `2026-11-30`).
fn tahun_dari_clock(rows: &[Record]) -> String {
    const KOSONG: &str = "";
    const EMPAT: usize = 4;
    const LIMA: usize = 5;

    let date = rows
        .first()
        .map(|r| r.get_or("date", KOSONG))
        .unwrap_or(KOSONG);
    if date.len() < LIMA || !date.is_ascii() {
        return String::new();
    }
    let tahun = &date[..EMPAT];
    if tahun.bytes().all(|b| b.is_ascii_digit()) {
        tahun.to_string()
    } else {
        String::new()
    }
}

/// RouterOS menulis `nov/30 04:11:26` tanpa tahun. Tahun jam router ditambahkan
/// supaya `waktuLengkap()` menampilkan `30 Nov 2026 04:11:26`, bukan `nov/30 ...`.
fn tanggal_dan_jam(mentah: &str, tahun: &str) -> (String, String) {
    let value = mentah.trim();
    if value.is_empty() || value == "-" {
        return ("-".to_string(), "-".to_string());
    }
    let mut bagian = value.splitn(2, char::is_whitespace);
    let depan = bagian.next().unwrap_or("").trim();
    let belakang = bagian.next().unwrap_or("").trim();
    if belakang.is_empty() {
        // Log demo hanya berisi jam; tidak ada tanggal yang perlu diubah.
        return (String::new(), depan.to_string());
    }
    let date = if depan.matches('/').count() == 1 && !tahun.is_empty() {
        format!("{depan}/{tahun}")
    } else {
        depan.to_string()
    };
    (date, belakang.to_string())
}

impl LogRow {
    fn dari_record(r: &Record, tahun: &str) -> Self {
        let (date, time) = tanggal_dan_jam(r.get_or("time", "-"), tahun);
        LogRow {
            date,
            time,
            topics: r.get_or("topics", "-").to_string(),
            message: r.get_or("message", "-").to_string(),
        }
    }
}

/// Apakah satu baris log perlu ditampilkan di halaman Log Hotspot.
///
/// Topik hotspot selalu dipakai. Activity script ZhaaMon memakai topik
/// `script,info`/`script,warning`, jadi harus diikutsertakan secara eksplisit.
/// Baris `system,info` (misalnya "changed script settings" yang menyertakan
/// seluruh source script) sengaja dibuang: isinya sangat panjang dan hanya
/// noise di UI, bukan aktivitas script.
pub(crate) fn log_perlu_ditampilkan(topics: &str, message: &str) -> bool {
    // Sisa script debug sementara (sudah dihapus dari router) bukan aktivitas
    // ZhaaMon yang berguna di UI.
    if message.contains("ZhaaMonDBG") {
        return false;
    }
    topics.contains("hotspot") || (topics.contains("script") && message.contains("ZhaaMon"))
}

/// Log router (topik hotspot + aktivitas script ZhaaMon).
///
/// Catatan penting: `/log/print` di RouterOS 7 **tidak mendukung kueri** -
/// `?topics~hotspot` dijawab `!done` tanpa baris (terverifikasi di hAP lite
/// RouterOS 7.24.5: 338 baris bertopik hotspot ada, tetapi semua bentuk kueri
/// balas 0). Karena itu seluruh log diambil lalu disaring di sini.
pub async fn hotspot_log(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> AppResult<Json<Vec<LogRow>>> {
    if crate::handlers::demo::is_demo(&id) {
        let list = demo::demo_logs();
        return Ok(Json(list.clone()));
    }
    let rows = mt_rows(&state, &id, "/log/print").await?;
    // Jam router dipakai sebagai sumber tahun, sama seperti pada Dashboard.
    // Bila jam gagal dibaca, biarkan tanggal log apa adanya.
    let tahun = mt_rows(&state, &id, "/system/clock/print")
        .await
        .map(|clock| tahun_dari_clock(&clock))
        .unwrap_or_default();
    let hotspot: Vec<&Record> = rows
        .iter()
        .filter(|r| log_perlu_ditampilkan(r.get_or("topics", ""), r.get_or("message", "")))
        .collect();
    // Batasi 200 baris terakhir supaya ringan.
    let start = hotspot.len().saturating_sub(200);
    Ok(Json(
        hotspot[start..]
            .iter()
            .map(|r| LogRow::dari_record(r, &tahun))
            .collect(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clock(date: &str) -> Vec<Record> {
        let mut r = Record::new();
        r.insert("date", date.to_string());
        vec![r]
    }

    fn baris(waktu: &str) -> Record {
        let mut r = Record::new();
        r.insert("time", waktu.to_string());
        r.insert("topics", "hotspot,info".to_string());
        r.insert("message", "halo".to_string());
        r
    }

    #[test]
    fn tahun_diambil_dari_jam_router() {
        assert_eq!(tahun_dari_clock(&clock("2026-11-30")), "2026");
        assert_eq!(tahun_dari_clock(&clock("2026-11-30 04:54:13")), "2026");
        assert_eq!(tahun_dari_clock(&clock("nov/30/2026")), "");
        assert_eq!(tahun_dari_clock(&[]), "");
    }

    #[test]
    fn waktu_log_dilengkapi_tahun_dari_clock() {
        let row = LogRow::dari_record(&baris("nov/30 04:11:26"), "2026");
        assert_eq!(row.date, "nov/30/2026");
        assert_eq!(row.time, "04:11:26");
        assert_eq!(row.topics, "hotspot,info");
        assert_eq!(row.message, "halo");
    }

    #[test]
    fn bentuk_waktu_lain_tidak_dirusak() {
        let row = LogRow::dari_record(&baris("2026-11-30 04:11:26"), "2027");
        assert_eq!(row.date, "2026-11-30");
        let row = LogRow::dari_record(&baris("11/30/2026 04:11:26"), "2027");
        assert_eq!(row.date, "11/30/2026");
        let row = LogRow::dari_record(&baris("10:42:18"), "2026");
        assert_eq!(row.date, "");
        assert_eq!(row.time, "10:42:18");
        let row = LogRow::dari_record(&baris("-"), "2026");
        assert_eq!(row.date, "-");
        assert_eq!(row.time, "-");
    }
}
