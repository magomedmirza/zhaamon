use super::expiry_template::{expiry_from_script, expiry_prefix_v6, EXPIRY_SUFFIX};
use super::ProfileReq;

#[test]
fn managed_v6_expiry_roundtrips() {
    let source = format!("{}86400s{}", expiry_prefix_v6(), EXPIRY_SUFFIX);
    assert_eq!(source.lines().count(), 1);
    assert_eq!(expiry_from_script(&source), Some("86400s"));
    assert!(!source.contains(":timestamp"));
}

/// RouterOS 7 menolak parameter tak dikenal dengan 422 ("unknown
/// parameter comment") - field lokal tidak boleh bocor ke params().
#[test]
fn params_tanpa_field_lokal() {
    let req = ProfileReq {
        name: "paket".into(),
        rate_limit: "1M/1M".into(),
        validity: "1d".into(),
        comment: "paket malam".into(),
        ..Default::default()
    };
    let keys: Vec<&str> = req.params().iter().map(|(k, _)| *k).collect();
    assert!(keys.contains(&"name"));
    assert!(keys.contains(&"rate-limit"));
    assert!(!keys.contains(&"comment"), "comment tidak boleh ke router");
    assert!(
        !keys.contains(&"validity"),
        "validity tidak boleh ke router"
    );
}

/// `on-login` adalah properti SAH profil RouterOS 7 - ikut params() bila
/// diisi; `Some("")` tetap dikirim (perintah hapus script); `None` tidak
/// menghasilkan param apa pun (tidak diubah).
#[test]
fn params_on_login() {
    use super::ProfileReq;

    let isi = ProfileReq {
        on_login: Some(" :log ZHAAEXP ".into()),
        ..Default::default()
    };
    assert_eq!(isi.params(), vec![("on-login", ":log ZHAAEXP")]);

    let hapus = ProfileReq {
        on_login: Some(String::new()),
        ..Default::default()
    };
    assert_eq!(hapus.params(), vec![("on-login", "")]);

    let tanpa = ProfileReq::default();
    assert!(tanpa.params().is_empty(), "None = tidak diubah");
}

/// Jenis kode voucher: "angka" hanya digit, "huruf" hanya kapital, dan
/// "campur" boleh keduanya - semuanya tanpa karakter membingungkan 0/O/1/I.
#[test]
fn random_code_jenis() {
    use super::random_code;

    let angka = random_code(40, "angka");
    assert_eq!(angka.len(), 40);
    assert!(angka.chars().all(|c| c.is_ascii_digit()), "angka: {angka}");
    assert!(!angka.contains(['0', '1']), "0/1 harus dihindari: {angka}");

    let huruf = random_code(40, "huruf");
    assert_eq!(huruf.len(), 40);
    assert!(
        huruf.chars().all(|c| c.is_ascii_uppercase()),
        "huruf: {huruf}"
    );
    assert!(!huruf.contains(['O', 'I']), "O/I harus dihindari: {huruf}");

    // "kapital" (dan default "campur") = huruf BESAR + angka.
    let kapital = random_code(200, "kapital");
    assert!(kapital.chars().all(|c| c.is_ascii_alphanumeric()));
    assert!(
        kapital.chars().any(|c| c.is_ascii_digit()),
        "kapital: {kapital}"
    );
    assert!(
        kapital.chars().any(|c| c.is_ascii_uppercase()),
        "kapital: {kapital}"
    );
    assert!(
        !kapital.contains(['0', '1', 'O', 'I']),
        "kapital: {kapital}"
    );

    let campur = random_code(200, "campur");
    assert!(campur.chars().all(|c| c.is_ascii_alphanumeric()));
    assert!(
        campur.chars().any(|c| c.is_ascii_digit()),
        "campur: {campur}"
    );
    assert!(
        campur.chars().any(|c| c.is_ascii_uppercase()),
        "campur: {campur}"
    );
    assert!(!campur.contains(['0', '1', 'O', 'I']), "campur: {campur}");
}

/// Username/sandi voucher: awalan opsional, sandi bisa sama atau berbeda.
#[test]
fn pair_voucher_aturan() {
    use crate::services::vouchers::pair_voucher;

    let (n, p) = pair_voucher("VK", 6, "campur", true);
    assert!(n.starts_with("VK-"), "nama: {n}");
    assert_eq!(n, p, "sandi = username saat same_password");

    let (n2, p2) = pair_voucher("", 6, "angka", true);
    assert_eq!(n2.len(), 6, "tanpa awalan = kode apa adanya: {n2}");
    assert!(!n2.contains('-'), "tanpa awalan tak ada tanda hubung: {n2}");
    assert_eq!(n2, p2);

    let (n3, p3) = pair_voucher("VK", 6, "huruf", false);
    assert!(n3.starts_with("VK-") && p3.starts_with("VK-"));
    assert_ne!(n3, p3, "sandi harus beda dari username: {n3} / {p3}");

    let (n4, p4) = pair_voucher("", 6, "campur", false);
    assert_eq!(n4.len(), 6);
    assert!(
        !p4.contains('-'),
        "tanpa awalan, sandi juga tanpa hubung: {p4}"
    );
    assert_ne!(n4, p4);
}

/// Limit profil (meta lokal) disalin ke voucher: masa aktif -> limit-uptime,
/// kuota -> limit-bytes-*. Yang kosong tidak dikirim sama sekali.
#[test]
fn limit_profil_disalin_ke_voucher() {
    use crate::services::vouchers::limit_dari_meta;
    use crate::store::ProfileMeta;

    let m = ProfileMeta {
        validity: Some(" 6h ".into()),
        limit_bytes_total: Some(52428800),
        limit_bytes_down: Some(31457280),
        limit_bytes_up: Some(20971520),
        ..Default::default()
    };
    assert_eq!(
        limit_dari_meta(&m),
        vec![
            ("limit-uptime", "6h".to_string()),
            ("limit-bytes-total", "52428800".to_string()),
            ("limit-bytes-in", "31457280".to_string()),
            ("limit-bytes-out", "20971520".to_string()),
        ]
    );

    // Semua kosong -> tidak ada param limit (voucher tanpa batas).
    assert!(limit_dari_meta(&ProfileMeta::default()).is_empty());

    // validity hanya berisi spasi = dianggap kosong.
    let spasi = ProfileMeta {
        validity: Some("   ".into()),
        ..Default::default()
    };
    assert!(limit_dari_meta(&spasi).is_empty());
}

#[test]
fn template_dan_masa_berlaku_di_on_login() {
    use super::expiry_template::{
        expiry_from_script, on_login_with_template, split_on_login, LEGACY_EXPIRY_PREFIX,
    };
    use crate::services::vouchers::limit_dari_meta;
    use crate::store::ProfileMeta;

    let custom = ":log info \"Login\";\r\n";
    let comment = "Voucher \"malam\"\nPaket promo";
    let req = ProfileReq {
        replace_template: true,
        validity: "6h".into(),
        expiry: "1d".into(),
        comment: comment.into(),
        limit_bytes_total: Some(8192),
        ..Default::default()
    };
    let (packed, _) = on_login_with_template(&req, ProfileMeta::default(), custom).unwrap();
    let (metadata, script) = split_on_login(&packed).unwrap();
    let metadata = metadata.unwrap();
    assert_eq!(metadata.comment.as_deref(), Some(comment));
    assert_eq!(metadata.expiry.as_deref(), Some("1d"));
    assert!(script.starts_with(custom));
    assert_eq!(script.lines().find_map(expiry_from_script), Some("86400s"));
    assert_eq!(
        expiry_from_script(&format!("{LEGACY_EXPIRY_PREFIX}1d{EXPIRY_SUFFIX}")),
        Some("1d")
    );
    assert_eq!(
        limit_dari_meta(&metadata),
        [
            ("limit-uptime", "6h".into()),
            ("limit-bytes-total", "8192".into())
        ]
    );

    let clear = ProfileReq {
        replace_template: true,
        ..Default::default()
    };
    let (packed, _) = on_login_with_template(&clear, metadata, &packed).unwrap();
    let (metadata, script) = split_on_login(&packed).unwrap();
    assert!(limit_dari_meta(&metadata.unwrap()).is_empty());
    assert_eq!(script, custom);
}
