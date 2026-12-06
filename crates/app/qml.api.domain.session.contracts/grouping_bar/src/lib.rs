//! The GroupingBar's session contract: the port for the source the whole UI
//! shares.
//!
//! The session holds what the user chose; it never computes what a choice
//! means (the domain does) and never saves it (the data layer does).

pub mod grouping_session;

pub use grouping_session::GroupingSession;
