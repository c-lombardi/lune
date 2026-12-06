//! The player's session state: the volume, the saves, the plays, and the row
//! the queue pane marks.
//!
//! [`SharedPlayerSession`] implements `domain-session-player-contracts::PlayerSession`
//! over the state the whole UI shares (`domain-session-bench-library-player-preferences-queue-startup-window-layout`), and hands the
//! queue pane's notice to a small port the app implements.
//!
//! The API depends on the contract, so this can be swapped or faked.

pub mod contracts;
pub mod shared_player_session;

pub use contracts::CurrentRowNotice;
pub use shared_player_session::SharedPlayerSession;
