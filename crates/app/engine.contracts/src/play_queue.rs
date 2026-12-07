use crate::{EntryId, QueueEntry};

/// What the engine needs from the queue it plays.
pub trait PlayQueue: Send + Sync {
    /// `id` as the queue makes it now, or `None` once it is no longer in it.
    fn entry(&self, id: EntryId) -> Option<QueueEntry>;

    /// The entry that plays when `id` ends (`id` itself to repeat it), or
    /// `None` at the end of the queue (or if `id` is no longer in the queue).
    fn next_after(&self, id: EntryId) -> Option<QueueEntry>;
    fn previous_before(&self, id: EntryId) -> Option<QueueEntry>;

    /// The entry skipping forward from `id` goes to, which is never `id`
    /// repeated.
    fn skip_after(&self, id: EntryId) -> Option<QueueEntry> {
        self.next_after(id)
    }
}
