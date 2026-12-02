//! Encode/decode panjang kata dan kalimat RouterOS API.

use super::Record;

/// Encode panjang kata (identik `encodeLen` di versi TS).
pub fn encode_len(len: usize) -> Vec<u8> {
    if len < 0x80 {
        vec![len as u8]
    } else if len < 0x4000 {
        vec![((len >> 8) | 0x80) as u8, len as u8]
    } else if len < 0x200_000 {
        vec![((len >> 16) | 0xc0) as u8, (len >> 8) as u8, len as u8]
    } else if len < 0x1000_0000 {
        vec![
            ((len >> 24) | 0xe0) as u8,
            (len >> 16) as u8,
            (len >> 8) as u8,
            len as u8,
        ]
    } else {
        vec![
            0xf0,
            (len >> 24) as u8,
            (len >> 16) as u8,
            (len >> 8) as u8,
            len as u8,
        ]
    }
}

/// Decode panjang kata dari buffer -> `(panjang_kata, jumlah_byte_terpakai)`.
/// `None` kalau buffer belum lengkap.
pub fn decode_len(buf: &[u8]) -> Option<(usize, usize)> {
    let f = *buf.first()?;
    if f < 0x80 {
        return Some((f as usize, 1));
    }
    if f < 0xc0 {
        if buf.len() < 2 {
            return None;
        }
        return Some(((((f & 0x3f) as usize) << 8) | buf[1] as usize, 2));
    }
    if f < 0xe0 {
        if buf.len() < 3 {
            return None;
        }
        return Some((
            (((f & 0x1f) as usize) << 16) | ((buf[1] as usize) << 8) | buf[2] as usize,
            3,
        ));
    }
    if f < 0xf0 {
        if buf.len() < 4 {
            return None;
        }
        return Some((
            (((f & 0x0f) as usize) << 24)
                | ((buf[1] as usize) << 16)
                | ((buf[2] as usize) << 8)
                | buf[3] as usize,
            4,
        ));
    }
    if buf.len() < 5 {
        return None;
    }
    Some((
        ((buf[1] as usize) << 24)
            | ((buf[2] as usize) << 16)
            | ((buf[3] as usize) << 8)
            | buf[4] as usize,
        5,
    ))
}

/// Encode satu kalimat (daftar kata + terminator 0).
pub fn encode_sentence(words: &[String]) -> Vec<u8> {
    let mut buf = Vec::new();
    for w in words {
        buf.extend_from_slice(&encode_len(w.len()));
        buf.extend_from_slice(w.as_bytes());
    }
    buf.push(0);
    buf
}

/// Parse kata-kata atribut (`=key=val`) menjadi [`Record`].
pub(super) fn parse_attrs(words: &[String]) -> Record {
    let mut rec = Record::new();
    for w in words {
        if let Some(rest) = w.strip_prefix('=') {
            if let Some(i) = rest.find('=') {
                rec.insert(&rest[..i], rest[i + 1..].to_string());
            }
        }
    }
    rec
}
