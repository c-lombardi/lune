//! The domain layer: the business rules, and the state and data they are
//! carried out through, in the folders under this one — [`session`] and
//! [`data`], which mirror `crates/app/qml.api.domain.session` and
//! `crates/app/qml.api.domain.data`.
//!
//! The unsliced objects still hold their rules beside their QML objects in
//! `../` until each is sliced into a `crates/app/qml.api.domain/<feature>`
//! crate.

pub mod data;
pub mod session;
