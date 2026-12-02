use crate::services::profiles as expiry_template;
mod profile;
mod profile_ops;
#[cfg(test)]
mod tests;
mod vouchers;

pub(super) use self::expiry_template::{has_expiry_script, CLOCK_V6};
pub use self::profile::{hotspot_profiles, ProfileReq, ProfileRow};
pub use self::profile_ops::{
    create_profile, delete_profile, find_profile_name, update_profile, ProfileCreated,
};
pub use self::vouchers::{
    create_vouchers, default_code_len, default_code_type, default_prefix, default_same_password,
    random_code, Voucher, VoucherBatch, VoucherFailure, VoucherReq,
};
