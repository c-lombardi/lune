use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant, SystemTime};

use lune_core::{LeftOut, Library};

use super::job::Job;
use super::notify::Notify;
use super::reach::Reach;
use super::resolve::Resolve;
use super::running::Running;
use super::scan::Scan;
use super::startup_scan::StartupScan;
use super::watch::Watch;
use super::watching::Watching;
use crate::contracts::SessionSaves;
use crate::writer::Writes;

pub(crate) struct Coordinator {
    /// Read-only: the writer writes.
    pub(crate) library: Option<Library>,
    pub(crate) db_path: PathBuf,
    pub(crate) folders: Vec<PathBuf>,
    pub(crate) thumbnail_dir: Option<PathBuf>,
    pub(crate) startup_scan: StartupScan,
    pub(crate) publish_delay: Duration,
    pub(crate) stall_deadline: Duration,
    pub(crate) now: Box<dyn Fn() -> SystemTime + Send>,
    pub(crate) watch: Watch,
    pub(crate) resolve: Resolve,
    /// When each folder is due its periodic rescan: [`RESCAN_EVERY`](super::RESCAN_EVERY)
    /// after its last scan of the whole folder.
    pub(crate) rescans: HashMap<PathBuf, SystemTime>,
    pub(crate) watching: HashMap<PathBuf, Watching>,
    pub(crate) setups: u64,
    pub(crate) reach: HashMap<PathBuf, Reach>,
    pub(crate) probes: u64,
    /// A prune waits for the folders' probes.
    pub(crate) prune_due: bool,
    /// What to scan after the running scan, with none inside another.
    pub(crate) queue: Vec<Scan>,
    pub(crate) scans: u64,
    pub(crate) running: Option<Running>,
    /// The folders of scans set aside whose threads haven't ended, by scan
    /// id. Such a folder isn't scanned again until its thread ends, so a
    /// share that stopped answering holds one thread at most.
    pub(crate) abandoned: HashMap<u64, PathBuf>,
    /// Writes sent whose answer hasn't come back.
    pub(crate) waiting: usize,
    pub(crate) thumbnails_pruned: bool,
    pub(crate) jobs: Sender<Job>,
    pub(crate) writes: Writes,
    /// Where the writer reads the queue it saves, and reports a save that
    /// failed.
    pub(crate) session: Arc<dyn SessionSaves>,
    pub(crate) notify: Notify,
    /// What the scans saw but didn't add, as [`Update::LeftOut`](super::Update::LeftOut) sends it.
    pub(crate) left_out: Arc<Vec<LeftOut>>,
    /// When watched changes not sent yet are sent.
    pub(crate) publish_due: Option<Instant>,
}
