use crate::QueueRow;

/// Everything the queue pane shows at once.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct QueueView {
    /// In play order, one row per queued slot.
    pub rows: Vec<QueueRow>,
    /// The length of the rows the library knows, in milliseconds.
    pub total_ms: u64,
    /// The row playing or about to, when it is in the queue.
    pub current: Option<usize>,
}
