/// A library track, as the player presents it.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub id: i64,
    pub title: String,
    pub artist: Option<String>,
    /// The album's title: never empty, as the library stores a placeholder
    /// for a file without one.
    pub album: String,
    pub duration_ms: u64,
    /// The album's cover, when it has one.
    pub art_id: Option<i64>,
}
