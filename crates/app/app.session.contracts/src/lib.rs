//! The contract between the app's features and the session state they share.
//!
//! The session is its own layer: it owns the catalog, the current view, the
//! queue, the playlists and the settings the UI shows, and announces every
//! change through [`Change`]. Features read and write it only through
//! [`Session`]; the implementation and its Qt-thread delivery stay in the app.

mod session;

pub use session::Session;
pub use session_state_contracts::{Change, Listed, Save};
