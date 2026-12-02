//! Test untuk codec RouterOS.

use super::codec::parse_attrs;
use super::*;

#[test]
fn length_roundtrip() {
    for len in [
        0usize,
        1,
        127,
        128,
        0x3fff,
        0x4000,
        0x1f_ffff,
        0x20_0000,
        0x0fff_ffff,
        0x1000_0000,
        0x1234_5678,
    ] {
        let enc = encode_len(len);
        assert!(enc.len() <= 5);
        let (dec, used) = decode_len(&enc).expect("harus ter-decode");
        assert_eq!(dec, len, "len={len}");
        assert_eq!(used, enc.len(), "used untuk len={len}");
    }
}

#[test]
fn decode_partial_buffer_is_none() {
    assert_eq!(decode_len(&[]), None);
    assert_eq!(decode_len(&[0x80]), None); // butuh byte kedua
    assert_eq!(decode_len(&[0xc0, 0x01]), None); // butuh byte ketiga
    assert_eq!(decode_len(&[0xf0, 0, 0, 0]), None); // butuh 5 byte
}

#[test]
fn parse_attr_words() {
    let words: Vec<String> = vec![
        "=key=val=ue".to_string(),
        "=x=1".to_string(),
        "tanpa-tanda".to_string(),
    ];
    let rec = parse_attrs(&words);
    assert_eq!(rec.get("key").unwrap(), "val=ue");
    assert_eq!(rec.get("x").unwrap(), "1");
    // Kata tanpa `=` diabaikan -> hanya 2 atribut yang masuk.
    assert_eq!(rec.get("tanpa-tanda"), None);
}

#[test]
fn trap_login_dikenali() {
    assert!(MtError::Trap("cannot log in".into()).is_login_failure());
    assert!(MtError::Trap("login failed".into()).is_login_failure());
    assert!(!MtError::Trap("no such item".into()).is_login_failure());
    assert!(!MtError::Timeout.is_login_failure());
    assert!(MtError::Trap("cannot log in".into()).hint().is_some());
}
