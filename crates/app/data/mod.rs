//! The resources the features are carried out through: the connections an
//! object keeps to its threads, cover decoding, and the OS adapters in
//! [`platform`]. The shared connection port is `app-data-contracts`, surfaced
//! by [`connections`]; the rest is Qt- or platform-bound and stays here.

pub(crate) mod connections;
pub(crate) mod connections_provider;
pub(crate) mod covers;
pub(crate) mod library;
pub(crate) mod platform;
