use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};

use super::{EntryId, QueueEntry};
use crate::contracts::PlayQueue;

#[derive(Debug, Default)]
pub struct VecQueue {
    entries: Mutex<Vec<QueueEntry>>,
}

impl VecQueue {
    pub fn new(entries: Vec<QueueEntry>) -> Self {
        Self {
            entries: Mutex::new(entries),
        }
    }

    pub fn from_paths(paths: impl IntoIterator<Item = PathBuf>) -> Self {
        Self::new(
            paths
                .into_iter()
                .zip(0u64..)
                .map(|(path, i)| QueueEntry::new(EntryId(i), path))
                .collect(),
        )
    }

    pub fn first(&self) -> Option<QueueEntry> {
        self.lock().first().cloned()
    }

    /// Call `Player::queue_changed` afterwards.
    #[cfg(test)]
    pub fn set(&self, entries: Vec<QueueEntry>) {
        *self.lock() = entries;
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<QueueEntry>> {
        // The data is a plain Vec; a panic elsewhere can't leave it inconsistent.
        self.entries.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn position(entries: &[QueueEntry], id: EntryId) -> Option<usize> {
        entries.iter().position(|e| e.id == id)
    }
}

impl PlayQueue for VecQueue {
    fn entry(&self, id: EntryId) -> Option<QueueEntry> {
        let entries = self.lock();
        Self::position(&entries, id).map(|i| entries[i].clone())
    }

    fn next_after(&self, id: EntryId) -> Option<QueueEntry> {
        let entries = self.lock();
        let i = Self::position(&entries, id)?;
        entries.get(i + 1).cloned()
    }

    fn previous_before(&self, id: EntryId) -> Option<QueueEntry> {
        let entries = self.lock();
        let i = Self::position(&entries, id)?;
        i.checked_sub(1).and_then(|i| entries.get(i)).cloned()
    }
}
