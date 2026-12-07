//! The OS adapters the APIs use, behind the contracts in
//! `domain-data-platform-contracts`.
//!
//! [`media_controls`] is the media keys and the system Now Playing display;
//! [`file_manager`] shows a file selected in the system file manager.

pub mod file_manager;
pub mod media_controls;

#[cfg(all(test, target_os = "linux"))]
mod test_util;
