//! The library connections the features open besides the library thread's.
//! They call this contract; the gate lives in the private
//! `connections_provider`.

use app_core::LibraryReader;

pub use super::opening::Opening;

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

fn current() -> &'static dyn Connections {
    super::connections_provider::current()
}

pub fn open(unavailable: &str) -> Option<Box<dyn LibraryReader>> {
    current().open(unavailable)
}

pub fn opening() -> Box<dyn Opening> {
    current().opening()
}
