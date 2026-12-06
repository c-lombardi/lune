use std::time::Duration;

/// What the system Now Playing display shows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: Option<Duration>,
    /// A file URL the platform can fetch, if there is a cover.
    pub cover: Option<String>,
}
