use serde::{Deserialize, Serialize};

use super::status::ZhaaMonSetupStatus;

/// Permintaan pemasangan. `timpa = true` menulis ulang isi script/jadwal yang
/// sudah ada (dipakai tombol "Pasang ulang").
#[derive(Debug, Default, Deserialize)]
pub struct ZhaaMonSetupReq {
    #[serde(default)]
    pub timpa: bool,
}

/// Hasil pemasangan (dilaporkan apa adanya ke pemakai).
#[derive(Debug, Serialize)]
pub struct ZhaaMonSetupHasil {
    pub ok: bool,
    /// Apa yang BENAR-BENAR dibuat, mis. "script + jadwal".
    pub dibuat: String,
    pub status: ZhaaMonSetupStatus,
    /// Catatan penting (mis. NTP belum sinkron, profil belum ber-on-login).
    pub catatan: Vec<String>,
    /// Metadata `catatan` untuk klien i18n, sejajar indeksnya.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub catatan_i18n: Vec<serde_json::Value>,
}
