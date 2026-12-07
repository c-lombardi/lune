use std::path::PathBuf;

use crate::EntryId;

#[derive(Debug, Clone, PartialEq)]
pub struct QueueEntry {
    pub id: EntryId,
    pub path: PathBuf,
    /// Linear, applied to every sample. [`QueueEntry::new`] makes it 1.0.
    pub gain: f32,
}

impl QueueEntry {
    pub fn new(id: EntryId, path: PathBuf) -> Self {
        Self {
            id,
            path,
            gain: 1.0,
        }
    }
}
