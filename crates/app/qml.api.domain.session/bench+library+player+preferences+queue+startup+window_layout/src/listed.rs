/// Where some tracks are listed, to say what deleting them takes out.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Listed {
    /// How many of the tracks are in a playlist, and in how many playlists.
    pub in_playlists: usize,
    pub playlists: usize,
    pub queued: usize,
}
