/// A queued track the library knows, as the queue's rules need it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedTrack {
    pub track_id: i64,
    pub title: String,
    pub artist: Option<String>,
    pub duration_ms: u64,
    /// The album's cover, when it has one.
    pub art_id: Option<i64>,
}
