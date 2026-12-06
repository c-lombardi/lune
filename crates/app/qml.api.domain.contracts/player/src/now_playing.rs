/// The queue's current track as the player presents it: tag text with a
/// placeholder for what a file doesn't have, and its length in seconds.
///
/// The API builds it once per track, so its properties and anything else
/// that shows the track (the OS Now Playing display) agree.
#[derive(Debug, Clone, PartialEq)]
pub struct NowPlaying {
    pub track_id: i64,
    pub title: String,
    pub artist: String,
    pub album: String,
    /// The track's length, from its tags.
    pub duration_secs: f64,
}
