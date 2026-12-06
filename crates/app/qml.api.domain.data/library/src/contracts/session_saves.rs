use lune_core::{QueueCursor, QueueSnapshot};

/// What the writer needs from the session above it: the queue it saves, and
/// where a save that failed is shown.
///
/// The app implements it over the shared session, so this crate never depends
/// on the session's implementation.
pub trait SessionSaves: Send + Sync {
    /// The queue as it is now.
    fn snapshot(&self) -> QueueSnapshot;

    /// The queue's current item, shuffle, and repeat.
    fn cursor(&self) -> QueueCursor;

    /// Logs `message` and shows it to the user; called from the writer thread.
    fn report(&self, message: &str);
}
