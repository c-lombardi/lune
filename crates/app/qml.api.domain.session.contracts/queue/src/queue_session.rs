use crate::SessionListener;

/// Where playback is in the queue, as the Queue API sees it.
///
/// Implementations are thread-safe: the player reports the row from the UI
/// thread, and readers need no lock of their own.
pub trait QueueSession: Send + Sync {
    /// The row playing or about to, or `None` when nothing is.
    fn current(&self) -> Option<usize>;

    /// Makes `current` the row the UI marks, and tells the listeners if it
    /// changed.
    fn set_current(&self, current: Option<usize>);

    /// Registers `listener`, then tells it the current row, so it needs no
    /// separate read to catch up.
    fn subscribe(&self, listener: SessionListener);
}
