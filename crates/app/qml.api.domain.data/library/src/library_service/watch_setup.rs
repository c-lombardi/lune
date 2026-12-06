use std::path::PathBuf;

use super::watch_result::WatchResult;

/// A folder's watching set up on a thread of its own, sent back to the
/// library thread.
pub struct WatchSetup {
    pub(crate) folder: PathBuf,
    pub(crate) id: u64,
    pub(crate) result: WatchResult,
}
