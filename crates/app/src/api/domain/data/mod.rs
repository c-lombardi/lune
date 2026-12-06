//! The resources the rules are carried out through, one module each: the
//! library thread and its
//! writer ([`library`]), cover decoding ([`covers`]), the connections an
//! object keeps to its threads ([`connections`]), and the OS adapters in
//! [`platform`].

pub mod connections;
pub mod covers;
pub mod library;
pub mod platform;
