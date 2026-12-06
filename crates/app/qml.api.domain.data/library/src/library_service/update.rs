use std::sync::Arc;

use lune_core::{Catalog, LeftOut, MissingTrack, Queue};

use super::folder::Folder;
use super::saved_playlists::SavedPlaylists;

pub enum Update {
    /// The library, saved queue, and playlists on startup; always the first
    /// update. The playlists are `None` when the library couldn't be opened
    /// and read, so they aren't saved over.
    Loaded(Catalog, Queue, Option<SavedPlaylists>),
    /// The library changed on disk or in the folder list.
    Library(Catalog),
    /// The tracks whose files are missing; sent with every `Loaded` and `Library`.
    Missing(Vec<MissingTrack>),
    /// These tracks were deleted from the library (a folder was removed, or
    /// unavailable tracks were), and from the stored playlists. Sent before
    /// the `Library` or `Missing` without them.
    Deleted(Vec<i64>),
    Folders(Vec<Folder>),
    /// What the scans this run saw but didn't add, by resolved path and in
    /// path order; sent when it changes.
    LeftOut(Arc<Vec<LeftOut>>),
    /// What the thread is doing, or `None` when idle.
    Status(Option<String>),
    Error(String),
}
