use std::path::PathBuf;
use std::time::Duration;

use lune_core::ScanReport;

use super::probe::Probe;
use super::watch_setup::WatchSetup;

#[derive(Debug)]
pub enum Job {
    AddFolder(PathBuf),
    RemoveFolder(PathBuf),
    RescanAll,
    /// From a folder's watcher.
    Rescan {
        folder: PathBuf,
        dirs: Vec<PathBuf>,
    },
    /// Deletes these tracks if they are missing.
    ForgetMissing(Vec<i64>),
    ForgetAllMissing,
    /// From a folder's watch setup.
    Watched(WatchSetup),
    /// From a folder's probe.
    Probed(Probe),
    /// From a scan's thread, when it ends, with how long it took from the
    /// thread's start, leaving out waiting for the writer, unlike
    /// [`ScanReport::total_time`].
    Scanned {
        id: u64,
        result: lune_core::Result<ScanReport>,
        took: Duration,
    },
    /// From the writer.
    Pruned(lune_core::Result<Option<Vec<i64>>>),
    Forgot(lune_core::Result<Vec<i64>>),
    Recorded(lune_core::Result<()>),
    /// The writer refuses an abandoned scan's writes from now on.
    Abandoned,
    /// The writer ended, or didn't start: nothing is saved from then on.
    WriterClosed,
}
