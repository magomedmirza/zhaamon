mod client;
mod demo;
mod servers;
#[cfg(test)]
mod tests;

pub use self::client::{
    get_ntp_client, update_ntp_client, NtpClientReq, NtpServerInput, NtpServerPatch,
};
pub(super) use self::demo::demo_ntp_status;
pub use self::servers::{add_ntp_server, delete_ntp_server, update_ntp_server};
pub(super) use crate::services::ntp::read_ntp_status;
pub use crate::services::ntp::NtpClient;
