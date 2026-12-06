//! The Player's session contract: the state the whole UI shares, which the
//! player writes when a cue, an edit, or a new track changes it.
//!
//! The session holds the queue's cursor, the volume, and the track the views
//! mark; it never resolves a selection into tracks (the data layer does) and
//! never decides what a control means (the domain does).

pub mod player_session;

pub use player_session::PlayerSession;
pub use session_state_contracts::Save;
