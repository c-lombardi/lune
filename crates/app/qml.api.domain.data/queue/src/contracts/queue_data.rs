use lune_core::{ListTrack, MissingTrack};

use domain_data_queue_contracts::ChangedListener;

/// What the queue's data reads from the session above it: the queue's ids,
/// the library's tracks, and the ones that are missing.
///
/// The app implements it over the shared session, so this crate never depends
/// on the session's implementation.
pub trait QueueData: Send + Sync {
    /// The queue's track ids, in order, repeats included.
    fn queue_ids(&self) -> Vec<i64>;

    /// The library's track with `id`, if it has one.
    fn track(&self, id: i64) -> Option<ListTrack>;

    /// Every track the library has that is missing.
    fn missing(&self) -> Vec<MissingTrack>;

    /// Calls `listener` whenever the queue, the library, or the missing
    /// tracks change.
    fn subscribe(&self, listener: ChangedListener);
}
