use domain_grouping_bar_contracts::{GroupingListener, Selection};

/// The session's current source, as the GroupingBar sees it.
///
/// Implementations are thread-safe: QML changes the source on the UI thread
/// and reads it from wherever the API is called.
pub trait GroupingSession: Send + Sync {
    /// What is selected now, or `None` before anything is.
    fn current(&self) -> Option<Selection>;

    /// Makes `selection` the source the UI shows, and tells the listeners
    /// if it changed.
    fn set_current(&self, selection: Selection);

    /// Registers `listener`, then tells it the current selection if there
    /// is one, so it needs no separate read to catch up.
    fn subscribe(&self, listener: GroupingListener);
}
