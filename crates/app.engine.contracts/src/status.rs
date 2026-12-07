use std::time::Duration;

use crate::{EntryId, PlaybackState};

#[derive(Debug, Clone, PartialEq)]
pub struct Status {
    pub state: PlaybackState,
    /// The entry whose audio is being played (not decoded).
    pub entry: Option<EntryId>,
    /// Goes up each time playback of an entry starts, not when it seeks, so
    /// an entry played again (repeated) is told apart from its last
    /// playthrough. 0 while stopped.
    pub playthrough: u64,
    pub position: Duration,
    pub duration: Option<Duration>,
    /// Callbacks that ran out of audio while more was expected.
    pub underruns: u64,
    /// The output device reported an error (e.g. it was unplugged) and
    /// playback is silent.
    pub output_failed: bool,
    /// The output plays in place of the preferred device, which is
    /// connected again: reopen the player to switch back.
    pub preferred_back: bool,
    pub output_rate: u32,
    pub output_channels: usize,
}
