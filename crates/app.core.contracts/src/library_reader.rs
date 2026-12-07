use std::collections::HashSet;
use std::path::{Path, PathBuf};

use lune_core::{Result, TrackProperties};

/// The reads the app's worker threads make on their own library connections.
pub trait LibraryReader: Send {
    fn search_ids(&self, text: &str) -> Result<HashSet<i64>>;
    fn track_properties(&self, id: i64) -> Result<Option<TrackProperties>>;
    fn thumbnail(&self, art_id: i64, dir: &Path, size: u32) -> Result<Option<PathBuf>>;
}
