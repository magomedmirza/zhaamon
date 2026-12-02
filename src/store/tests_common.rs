//! Helper bersama untuk test penyimpanan.

use std::fs;
use std::path::PathBuf;

use super::{RouterInput, Store, ROUTERS_FILE};

pub(super) fn temp_store(label: &str) -> (Store, PathBuf) {
    let dir = std::env::temp_dir().join(format!("zhaamon-store-{label}-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&dir).unwrap();
    let store = Store::with_file(dir.join(ROUTERS_FILE));
    (store, dir)
}

pub(super) fn input(name: &str, host: &str) -> RouterInput {
    RouterInput {
        name: name.into(),
        host: host.into(),
        port: 8728,
        username: "admin".into(),
        password: "rahasia".into(),
        use_tls: false,
        tls_fingerprint: String::new(),
        profile_source_id: None,
    }
}
