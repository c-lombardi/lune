use crate::RowState;

/// One row of the queue pane: a queued slot, resolved as far as the
/// library allows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueRow {
    pub track_id: i64,
    pub title: String,
    pub artist: Option<String>,
    /// `None` for a track the library cannot say the length of.
    pub duration_ms: Option<u64>,
    pub art_id: Option<i64>,
    pub state: RowState,
}
