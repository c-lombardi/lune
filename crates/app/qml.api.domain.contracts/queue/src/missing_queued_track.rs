/// A queued track whose file is gone: known by the last scan, so it still
/// has a title and artist, but no duration or cover to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingQueuedTrack {
    pub track_id: i64,
    pub title: String,
    pub artist: Option<String>,
}
