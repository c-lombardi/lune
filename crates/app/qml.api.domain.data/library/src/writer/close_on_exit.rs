use std::sync::mpsc::Sender;

use super::writes::Writes;
use crate::library_service::Job;

/// Closes the writes and sends [`Job::WriterClosed`] when the writer ends,
/// even by panicking, or doesn't start, so no one waits for an answer that
/// can't come.
pub(crate) struct CloseOnExit {
    pub(crate) writes: Writes,
    pub(crate) jobs: Sender<Job>,
}
