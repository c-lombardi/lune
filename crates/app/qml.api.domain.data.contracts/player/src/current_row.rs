/// The queue row playback is on, and what is queued there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentRow {
    /// Where the row is in the queue as it is now.
    pub row: usize,
    /// The queued slot, which stays the same when rows move.
    pub slot: u64,
    /// The track's id, or `None` when the library no longer has it.
    pub track_id: Option<i64>,
}
