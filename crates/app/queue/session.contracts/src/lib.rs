//! The Queue's session contract: the port for the row the player is on,
//! which the whole UI shares.
//!
//! The session holds where playback is; it never resolves the queue into
//! rows (the domain does) and never reads the library (the data layer does).

pub mod queue_session;
pub mod session_listener;

pub use queue_session::QueueSession;
pub use session_listener::SessionListener;
