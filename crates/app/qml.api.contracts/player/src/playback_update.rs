use crate::CurrentTrack;

/// What a poll of the audio output says QML should show.
#[derive(Debug, Clone, PartialEq)]
pub struct PlaybackUpdate {
    pub playing: bool,
    pub position_secs: f64,
    /// `None` while the engine doesn't know the length, so the view keeps
    /// the one it has.
    pub duration_secs: Option<f64>,
    /// The queue's current track, when it moved since the last poll.
    pub current: Option<CurrentTrack>,
}
