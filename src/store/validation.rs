//! Validasi kecil untuk input router.

use super::StoreError;

pub(super) fn wajib_isi(value: &str, label: &str) -> Result<String, StoreError> {
    let v = value.trim();
    if v.is_empty() {
        return Err(StoreError::Validation(format!("{label} wajib diisi")));
    }
    Ok(v.to_string())
}

pub(super) fn port_valid(port: u16) -> Result<u16, StoreError> {
    if port == 0 {
        return Err(StoreError::Validation(
            "port harus 1\u{2013}65535 (biasanya 8728 atau 8729)".to_string(),
        ));
    }
    Ok(port)
}

pub(super) fn sama_host(a: &str, b: &str) -> bool {
    a.trim().eq_ignore_ascii_case(b.trim())
}
