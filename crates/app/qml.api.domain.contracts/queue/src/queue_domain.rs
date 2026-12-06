use crate::{QueueSnapshot, QueueView};

/// The queue's rules: what the pane shows for the queue as it is now.
///
/// Implementations are pure: the same snapshot and current row always give
/// the same view, with no I/O and no clock.
pub trait QueueDomain: Send + Sync {
    /// Resolves `snapshot`'s slots into rows, totals their durations, and
    /// keeps `current` only when it is a row of this queue.
    fn view(&self, snapshot: &QueueSnapshot, current: Option<usize>) -> QueueView;
}
