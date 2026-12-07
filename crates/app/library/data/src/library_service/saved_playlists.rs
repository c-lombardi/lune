use lune_core::{ListId, Playlist};

pub struct SavedPlaylists {
    pub playlists: Vec<Playlist>,
    /// No stored list has it, so a new playlist can.
    pub unused_id: ListId,
}
