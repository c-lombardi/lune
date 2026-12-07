use app_core_contracts::LibraryReader;

use crate::Opening;

/// The library connections the features open for their own threads.
pub trait Connections: Send + Sync {
    /// Opens the library for a worker once the library thread has opened it.
    /// `None` if either couldn't: the library thread's failure is already
    /// shown, and the worker's is shown with `unavailable`, what the user
    /// loses without it.
    fn open(&self, unavailable: &str) -> Option<Box<dyn LibraryReader>>;

    /// What the library thread tells the waiting connections, for its
    /// notifier to keep: whether it opened the library, or, if it is dropped
    /// first (the thread ended or never started), that it didn't.
    fn opening(&self) -> Box<dyn Opening>;
}
