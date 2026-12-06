//! The GroupingBar's session state.
//!
//! The session owns only what is shared and current: which source the UI is
//! showing. It holds no business rules and does no I/O here; the API asks it
//! to remember a choice the domain resolved.

pub mod shared_grouping_session;

pub use shared_grouping_session::SharedGroupingSession;
