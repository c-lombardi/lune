use std::path::Path;
use std::sync::Arc;
use std::sync::mpsc::Sender;

use super::job::Job;
use super::watch_result::WatchResult;

/// Starts watching a folder, sending its changes as [`Job::Rescan`]:
/// [`watch_folder`](super::watch_folder) outside tests.
pub type Watch = Arc<dyn Fn(&Path, Sender<Job>) -> WatchResult + Send + Sync>;
