//! The player's data: shapes the queue and the library into what
//! [`PlayerSource`](domain_data_player_contracts::PlayerSource) answers,
//! reading them through [`PlayerData`], which the app implements over the
//! shared session.
//!
//! [`SessionPlayer`] is the only implementation; the API depends on
//! `domain-data-player-contracts::PlayerSource`, so it can be swapped or
//! faked.

mod contracts;
pub mod session_player;

pub use contracts::{PlayerData, QueueState};
pub use session_player::SessionPlayer;
