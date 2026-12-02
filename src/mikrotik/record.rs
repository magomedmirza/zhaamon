//! `Record` — satu baris balasan RouterOS, tanpa sentinel `"-"`.
//!
//! Router mengirim tiap baris (`!re`) sebagai atribut `=key=value`. Dulu baris
//! itu dipakai langsung sebagai `BTreeMap<String, String>` sehingga setiap
//! handler menulis `.get("x").map(String::as_str).unwrap_or("-")` sendiri-sendiri
//! — sumber duplikasi terbesar di `handlers/`. Sekarang pemetaan ke DTO bertipe
//! ditulis sekali lewat [`FromRecord`].

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{self, Deserializer, Visitor};
use serde::{Deserialize, Serialize, Serializer};

/// Satu baris record RouterOS: atribut → nilai (semua string di wire).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record(BTreeMap<String, String>);

impl Record {
    pub fn new() -> Self {
        Self(BTreeMap::new())
    }

    /// Simpan satu atribut (dipakai saat membangkitkan `Record` dari wire).
    pub fn insert(&mut self, key: &str, value: String) {
        self.0.insert(key.to_string(), value);
    }

    /// Nilai mentah; `None` bila router tidak mengirim field itu.
    ///
    /// `None` berarti "router tidak mengirim" — beda dengan string kosong yang
    /// memang nilai aslinya. Pakai [`Self::get_or`] untuk nilai default.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.0.get(key).map(String::as_str)
    }

    /// Nilai atau `default` bila field tidak ada — pengganti
    /// `.get(..).map(String::as_str).unwrap_or(default)`.
    pub fn get_or<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.get(key).unwrap_or(default)
    }

    /// `.id` RouterOS (mis. `*1`); kosong bila tidak ada.
    pub fn id(&self) -> &str {
        self.get_or(".id", "")
    }

    /// Angka bila field ada dan bisa di-parse.
    pub fn get_num(&self, key: &str) -> Option<u64> {
        self.get(key).and_then(|v| v.trim().parse().ok())
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.0.contains_key(key)
    }

    /// Boolean RouterOS (`yes`/`no`); `None` bila field tidak dikirim.
    pub fn get_ros_bool(&self, key: &str) -> Option<RosBool> {
        self.get(key).map(RosBool::from_ros)
    }

    /// Boolean RouterOS dengan nilai default (mis. `disabled` → `no`).
    pub fn get_ros_bool_or(&self, key: &str, default: RosBool) -> RosBool {
        self.get_ros_bool(key).unwrap_or(default)
    }
}

/// Nilai boolean RouterOS: di wire selalu `"yes"`/`"no"`.
///
/// Dipakai dua arah — membaca `disabled`/`dynamic` dari router dan mengirimnya
/// dari UI — supaya kata kunci mentah `"yes"`/`"no"` tidak lagi tersebar di
/// handler. Saat di-serialize jadi `"yes"`/`"no"` (bentuk yang sudah dipakai
/// frontend), saat di-deserialize menerima `"yes"`/`"no"` maupun `true`/`false`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RosBool(bool);

impl RosBool {
    pub const YES: RosBool = RosBool(true);
    pub const NO: RosBool = RosBool(false);

    /// Baca dari router: `yes`/`true`/`1` = aktif (tanpa peduli huruf besar).
    pub fn from_ros(v: &str) -> Self {
        let v = v.trim();
        RosBool(v.eq_ignore_ascii_case("yes") || v.eq_ignore_ascii_case("true") || v == "1")
    }

    /// Baca dari UI/JSON; `None` bila bukan nilai boolean yang dikenal —
    /// supaya pemanggil bisa membalas 422, bukan diam-diam mengabaikan.
    pub fn parse(v: &str) -> Option<Self> {
        let v = v.trim();
        if v.eq_ignore_ascii_case("yes") || v.eq_ignore_ascii_case("true") {
            Some(RosBool::YES)
        } else if v.eq_ignore_ascii_case("no") || v.eq_ignore_ascii_case("false") {
            Some(RosBool::NO)
        } else {
            None
        }
    }

    pub fn enabled(self) -> bool {
        self.0
    }

    /// Bentuk wire RouterOS / JSON: `"yes"` atau `"no"`.
    pub fn as_str(self) -> &'static str {
        if self.0 {
            "yes"
        } else {
            "no"
        }
    }
}

impl From<bool> for RosBool {
    fn from(v: bool) -> Self {
        RosBool(v)
    }
}

impl From<RosBool> for bool {
    fn from(v: RosBool) -> Self {
        v.0
    }
}

impl fmt::Display for RosBool {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for RosBool {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

impl<'de> Deserialize<'de> for RosBool {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct RosBoolVisitor;

        impl Visitor<'_> for RosBoolVisitor {
            type Value = RosBool;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(r#""yes"/"no" atau true/false"#)
            }

            fn visit_str<E: de::Error>(self, v: &str) -> Result<RosBool, E> {
                RosBool::parse(v)
                    .ok_or_else(|| E::custom(format!("nilai boolean tidak dikenal: {v:?}")))
            }

            fn visit_bool<E: de::Error>(self, v: bool) -> Result<RosBool, E> {
                Ok(RosBool(v))
            }
        }

        d.deserialize_any(RosBoolVisitor)
    }
}

/// Konversi baris router → DTO bertipe.
///
/// Dipakai [`crate::handlers::helpers::mt_list`] supaya handler cukup
/// mendeklarasikan struct + field-nya, tanpa `json!` satu per satu.
pub trait FromRecord: Sized {
    fn from_record(r: &Record) -> Self;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rec(pasangan: &[(&str, &str)]) -> Record {
        let mut r = Record::new();
        for (k, v) in pasangan {
            r.insert(k, (*v).to_string());
        }
        r
    }

    #[test]
    fn baca_field_dengan_default() {
        let r = rec(&[(".id", "*1"), ("name", "budi"), ("comment", "")]);
        assert_eq!(r.id(), "*1");
        assert_eq!(r.get("name"), Some("budi"));
        assert_eq!(r.get_or("name", "-"), "budi");
        // Field yang tidak dikirim → default; nilai kosong tetap kosong.
        assert_eq!(r.get("uptime"), None);
        assert_eq!(r.get_or("uptime", "-"), "-");
        assert_eq!(r.get_or("comment", "-"), "");
        assert_eq!(rec(&[]).id(), "");
    }

    #[test]
    fn angka_hanya_bila_bisa_di_parse() {
        let r = rec(&[("bytes-in", "1024"), ("uptime", "1d2h"), ("spasi", " 42 ")]);
        assert_eq!(r.get_num("bytes-in"), Some(1024));
        assert_eq!(r.get_num("uptime"), None);
        assert_eq!(r.get_num("spasi"), Some(42));
        assert_eq!(r.get_num("tidak-ada"), None);
    }

    #[test]
    fn bool_router_dibaca_dan_ditulis_sebagai_yes_no() {
        assert_eq!(RosBool::from_ros("yes"), RosBool::YES);
        assert_eq!(RosBool::from_ros("TRUE"), RosBool::YES);
        assert_eq!(RosBool::from_ros("1"), RosBool::YES);
        assert_eq!(RosBool::from_ros("no"), RosBool::NO);
        assert_eq!(RosBool::from_ros(""), RosBool::NO);
        assert_eq!(RosBool::NO.as_str(), "no");
        assert!(RosBool::YES.enabled());
        assert!(bool::from(RosBool::from(true)));
        assert!(!RosBool::NO.enabled());

        let r = rec(&[("disabled", "yes")]);
        assert_eq!(r.get_ros_bool_or("disabled", RosBool::NO), RosBool::YES);
        // Field tidak dikirim → default (router default `disabled` = no).
        assert_eq!(r.get_ros_bool_or("dynamic", RosBool::NO), RosBool::NO);
        assert_eq!(r.get_ros_bool("dynamic"), None);
    }

    #[test]
    fn parse_menolak_nilai_bukan_boolean() {
        assert_eq!(RosBool::parse("yes"), Some(RosBool::YES));
        assert_eq!(RosBool::parse("No"), Some(RosBool::NO));
        assert_eq!(RosBool::parse("true"), Some(RosBool::YES));
        assert_eq!(RosBool::parse("false"), Some(RosBool::NO));
        assert_eq!(RosBool::parse("mungkin"), None);
        assert_eq!(RosBool::parse(""), None);
    }

    #[test]
    fn serde_bolak_balik_yes_no() {
        // Serialize → string "yes"/"no" (kontrak frontend tidak berubah).
        assert_eq!(serde_json::to_string(&RosBool::YES).unwrap(), "\"yes\"");
        assert_eq!(serde_json::to_string(&RosBool::NO).unwrap(), "\"no\"");
        // Deserialize menerima string maupun boolean asli.
        assert_eq!(
            serde_json::from_str::<RosBool>("\"no\"").unwrap(),
            RosBool::NO
        );
        assert_eq!(
            serde_json::from_str::<RosBool>("true").unwrap(),
            RosBool::YES
        );
        assert!(serde_json::from_str::<RosBool>("\"mungkin\"").is_err());
    }

    /// DTO contoh: pemetaan field ditulis sekali, bukan `json!` per handler.
    #[derive(Debug, PartialEq)]
    struct Contoh {
        id: String,
        name: String,
        mac: String,
        bytes: Option<u64>,
        disabled: RosBool,
    }

    impl FromRecord for Contoh {
        fn from_record(r: &Record) -> Self {
            Contoh {
                id: r.id().to_string(),
                name: r.get_or("name", "-").to_string(),
                mac: r.get_or("mac-address", "-").to_string(),
                bytes: r.get_num("bytes-in"),
                disabled: r.get_ros_bool_or("disabled", RosBool::NO),
            }
        }
    }

    #[test]
    fn dto_dipetakan_dari_record() {
        let r = rec(&[
            (".id", "*3"),
            ("name", "voucher"),
            ("bytes-in", "2048"),
            ("disabled", "yes"),
        ]);
        assert_eq!(
            Contoh::from_record(&r),
            Contoh {
                id: "*3".into(),
                name: "voucher".into(),
                mac: "-".into(),
                bytes: Some(2048),
                disabled: RosBool::YES,
            }
        );
    }
}
