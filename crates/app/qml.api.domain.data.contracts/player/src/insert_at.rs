/// Where a selection goes in the queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertAt {
    /// Right after the current track, or at the front when nothing is
    /// current.
    Next,
    /// At the end.
    End,
}
