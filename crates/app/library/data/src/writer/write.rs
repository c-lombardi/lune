use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::time::{Duration, SystemTime};

use lune_core::{ScanApplied, ScanMode, ScanWrite};
use session_state_contracts::Save;

pub enum Write {
    /// Saved only where it is under a library folder, so a scan of a removed
    /// folder can't add its tracks back after they are pruned, and only for
    /// a scan not abandoned.
    Scan {
        scan: u64,
        write: ScanWrite,
        reply: Sender<lune_core::Result<ScanApplied>>,
    },
    /// The library folders from now on, and the roots their scans write
    /// under: each folder as configured and with links resolved, as the
    /// library thread last found them. The writer never reads the folders
    /// itself, so a network share that stops answering can't hold it up.
    Folders {
        folders: Vec<PathBuf>,
        roots: Vec<PathBuf>,
    },
    /// Forgets the scans of folders no longer listed, and removes the
    /// tracks under none of these roots, or none for `None` (a folder
    /// couldn't be reached); answered with [`Job::Pruned`](crate::library_service::Job::Pruned).
    Prune(Option<Vec<PathBuf>>),
    /// Answered with [`Job::Recorded`](crate::library_service::Job::Recorded).
    RecordScan {
        folder: PathBuf,
        at: SystemTime,
        mode: ScanMode,
        took: Duration,
    },
    /// Refuses the writes of this scan from now on, as its thread may still
    /// send them once its folder answers again; answered with
    /// [`Job::Abandoned`](crate::library_service::Job::Abandoned).
    Abandon(u64),
    /// Deletes these missing tracks, or all for `None`; answered with
    /// [`Job::Forgot`](crate::library_service::Job::Forgot).
    ForgetMissing(Option<Vec<i64>>),
    Save(Save),
    /// Answered once the urgent writes sent before it, such as the saves,
    /// are done; bulk ones may still wait.
    Flush(Sender<()>),
}
