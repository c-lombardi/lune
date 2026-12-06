use domain_queue_contracts::QueueSnapshot;

use crate::ChangedListener;

/// Where the queue's slots and the metadata resolving them come from.
pub trait QueueSource: Send + Sync {
    /// The queue as it is now, with the library metadata for its ids.
    ///
    /// A read, never a cached copy: the queue changes on the UI thread and
    /// the caller wants the newest one.
    fn snapshot(&self) -> QueueSnapshot;

    /// Calls `listener` whenever the queue, the library, or the missing
    /// tracks change.
    fn subscribe(&self, listener: ChangedListener);
}
