use std::collections::HashSet;
use std::path::{Path, PathBuf};

use app_core_contracts::LibraryReader;
use lune_core::{Library, Result, TrackProperties};

/// A read-only connection, exposed only through [`LibraryReader`].
pub struct OpenLibrary(Library);

impl OpenLibrary {
    pub fn new(library: Library) -> Self {
        Self(library)
    }
}

impl LibraryReader for OpenLibrary {
    fn search_ids(&self, text: &str) -> Result<HashSet<i64>> {
        self.0.search_ids(text)
    }

    fn track_properties(&self, id: i64) -> Result<Option<TrackProperties>> {
        self.0.track_properties(id)
    }

    fn thumbnail(&self, art_id: i64, dir: &Path, size: u32) -> Result<Option<PathBuf>> {
        self.0.thumbnail(art_id, dir, size)
    }
}
