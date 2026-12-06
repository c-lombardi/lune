//! What the `Player` singleton shows about the queue's current track.

/// The current track as the player presents it, or a placeholder for each
/// field when there is none. The API builds it once, so its properties and
/// anything else it reports (the OS Now Playing display) agree.
#[derive(Debug, Clone, PartialEq)]
pub struct NowPlayingView {
    pub track_id: i64,
    pub title: String,
    pub artist: String,
    pub album: String,
    /// The track's length, from its tags.
    pub duration_secs: f64,
}
