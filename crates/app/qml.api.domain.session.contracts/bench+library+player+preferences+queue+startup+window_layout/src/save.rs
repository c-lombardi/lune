use std::time::SystemTime;

use lune_core::Playlist;

/// What to save, as the session's edits describe it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Save {
    Queue,
    /// Only the current item, shuffle, or repeat changed.
    Cursor,
    /// Playback moved to another item: a cursor save that the next track
    /// change repeats.
    TrackChanged,
    /// Playback of a track (by id) started.
    Play(i64, SystemTime),
    /// All of them, as they are now.
    Playlists(Vec<Playlist>),
}
