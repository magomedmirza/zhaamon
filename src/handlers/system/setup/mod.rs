mod demo;
mod install;
mod status;
mod types;

pub use install::setup_zhaamon;
pub use status::{status_zhaamon, ZhaaMonSetupStatus};
pub use types::{ZhaaMonSetupHasil, ZhaaMonSetupReq};

#[cfg(test)]
pub(in crate::handlers::system) use demo::demo_setup_zhaamon;
#[cfg(test)]
pub(in crate::handlers::system) use status::ringkas_status;
