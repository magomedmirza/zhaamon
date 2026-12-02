use crate::handlers::devices::PoolRow;

/// Nama IP pool demo (sumber dropdown "Address pool" di form profil).
pub fn demo_ip_pools() -> Vec<PoolRow> {
    vec![
        PoolRow {
            name: "hs-pool".into(),
        },
        PoolRow {
            name: "voucher-pool".into(),
        },
        PoolRow {
            name: "default".into(),
        },
    ]
}
