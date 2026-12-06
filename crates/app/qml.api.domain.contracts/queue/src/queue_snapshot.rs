use crate::{MissingQueuedTrack, QueuedTrack};

/// What the data layer knows about the queue right now: the queued track
/// ids in play order, and the metadata that resolves them.
///
/// A queued id can be in neither list: the library dropped it, and the row
/// stays until the queue is loaded again.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct QueueSnapshot {
    pub ids: Vec<i64>,
    pub tracks: Vec<QueuedTrack>,
    pub missing: Vec<MissingQueuedTrack>,
}
