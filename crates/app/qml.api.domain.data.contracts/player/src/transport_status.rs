use crate::PlaybackState;

/// What the audio output reports at each poll.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TransportStatus {
    /// The queue slot whose audio plays, if any.
    pub entry: Option<u64>,
    /// Goes up each time playback of an entry starts, so an entry played
    /// again (repeated) is told apart from its last playthrough.
    pub playthrough: u64,
    pub state: PlaybackState,
    pub position_secs: f64,
    /// The entry's length, when the engine knows it.
    pub duration_secs: Option<f64>,
}
