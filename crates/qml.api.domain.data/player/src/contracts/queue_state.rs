use lune_core::Repeat;

use domain_data_player_contracts::CurrentRow;

/// The queue's modes and where playback is, read in one go.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct QueueState {
    /// The row playback is on, with its slot and track id.
    pub current: Option<CurrentRow>,
    pub shuffle: bool,
    pub repeat: Repeat,
    /// How far into the current slot playback had got.
    pub resume_secs: f64,
}
