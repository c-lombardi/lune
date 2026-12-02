//! The library thread: loads the library and saved queue, then keeps the DB
//! in line with the configured folders, reacting to the folder list, the
//! watchers, and the clock. It never scans, writes, or reads the folders
//! itself: each folder is watched ([`Watching`]) and probed ([`Reach`]) on
//! threads of its own, each scan runs on a thread of its own, one at a time,
//! and the [writer] saves. The UI only
//! receives [`Update`]s, and saves the folder list each [`Update::Folders`]
//! carries. No Qt here, so it is tested directly.

use std::cell::Cell;
use std::collections::HashMap;
use std::fmt;
use std::iter;
use std::mem::{self, Discriminant};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use lune_core::{
    Catalog, CoreError, FolderScan, FolderWatcher, LeftOut, LeftOutCounts, LeftOutReason, Library,
    ListId, MissingTrack, Playlist, Queue, ScanMode, ScanProgress, ScanReport, Settings,
    THOROUGH_SCAN_EVERY,
};

use crate::services::writer::{self, Write, Writes};

/// How long changes must settle before a watched folder is rescanned.
const WATCH_DELAY: Duration = Duration::from_secs(2);

/// How long the library waits to be sent after a watched change, so changes
/// arriving one after another, such as a slow download, are sent together
/// instead of reloading the whole library each time.
pub const PUBLISH_DELAY: Duration = Duration::from_secs(3);

/// How long after its last scan of the whole folder a folder is rescanned
/// (quickly), for changes the watcher can't see, such as ones made on a
/// network share by another machine.
pub const RESCAN_EVERY: Duration = Duration::from_secs(24 * 60 * 60);

/// How long a folder's probe has to answer before the folder counts as not
/// answering: its scans wait, and a prune removes nothing. Also how long a
/// probe's answer is trusted when a scan starts.
const PROBE_DEADLINE: Duration = Duration::from_secs(5);

/// How long a running scan can go without coming back from its folder
/// before it is set aside: its folder counts as not answering, and the next
/// scan starts. Longer than [`PROBE_DEADLINE`], as one file of a slow share,
/// or a disk spinning up, can take seconds.
pub const STALL_DEADLINE: Duration = Duration::from_secs(30);

/// How often scan progress is sent, at most.
const PROGRESS_EVERY: Duration = Duration::from_millis(250);

/// The longest the thread sleeps before checking the clock again. The wait is
/// on a monotonic clock, which may not count time the computer was asleep, so
/// the due time is checked against the wall clock.
const MAX_WAIT: Duration = Duration::from_secs(60 * 60);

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

pub type WatchResult = lune_core::Result<FolderWatcher>;

/// Starts watching a folder, sending its changes as [`Job::Rescan`]:
/// [`watch_folder`] outside tests.
pub type Watch = Arc<dyn Fn(&Path, Sender<Job>) -> WatchResult + Send + Sync>;

pub fn watch_folder(folder: &Path, jobs: Sender<Job>) -> WatchResult {
    let watched = folder.to_path_buf();
    let (watcher, mut failed) = FolderWatcher::start(
        std::slice::from_ref(&folder.to_path_buf()),
        WATCH_DELAY,
        move |dirs| {
            let _ = jobs.send(Job::Rescan {
                folder: watched.clone(),
                dirs,
            });
        },
    )?;
    match failed.pop() {
        Some((_, err)) => Err(err),
        None => Ok(watcher),
    }
}

/// A folder's watching set up on a thread of its own, sent back to the
/// library thread.
pub struct WatchSetup {
    folder: PathBuf,
    id: u64,
    result: WatchResult,
}

impl fmt::Debug for WatchSetup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WatchSetup")
            .field("folder", &self.folder)
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// Resolves a folder's links: [`std::fs::canonicalize`] outside tests.
pub type Resolve = Arc<dyn Fn(&Path) -> std::io::Result<PathBuf> + Send + Sync>;

/// A folder resolved on a thread of its own, sent back to the library
/// thread.
#[derive(Debug)]
pub struct Probe {
    folder: PathBuf,
    id: u64,
    result: std::io::Result<PathBuf>,
}

pub struct SavedPlaylists {
    pub playlists: Vec<Playlist>,
    /// No stored list has it, so a new playlist can.
    pub unused_id: ListId,
}

pub enum Update {
    /// The library, saved queue, and playlists on startup; always the first
    /// update. The playlists are `None` when the library couldn't be opened
    /// and read, so they aren't saved over.
    Loaded(Catalog, Queue, Option<SavedPlaylists>),
    /// The library changed on disk or in the folder list.
    Library(Catalog),
    /// The tracks whose files are missing; sent with every `Loaded` and `Library`.
    Missing(Vec<MissingTrack>),
    /// These tracks were deleted from the library (a folder was removed, or
    /// unavailable tracks were), and from the stored playlists. Sent before
    /// the `Library` or `Missing` without them.
    Deleted(Vec<i64>),
    Folders(Vec<Folder>),
    /// What the scans this run saw but didn't add, by resolved path and in
    /// path order; sent when it changes.
    LeftOut(Arc<Vec<LeftOut>>),
    /// What the thread is doing, or `None` when idle.
    Status(Option<String>),
    Error(String),
}

pub struct Folder {
    pub path: PathBuf,
    /// `None` if never scanned.
    pub scan: Option<FolderScan>,
}

/// How the folders are scanned at startup.
#[derive(Debug, Clone, Copy)]
pub struct StartupScan {
    pub mode: ScanMode,
    /// A quick scan of a folder is made thorough when its last thorough scan
    /// is older than this, or there was none.
    pub thorough_every: Option<Duration>,
}

impl StartupScan {
    pub fn from_settings(settings: &Settings) -> Self {
        Self {
            mode: settings.startup_scan,
            thorough_every: settings.daily_thorough_scan.then_some(THOROUGH_SCAN_EVERY),
        }
    }
}

type Notify = Arc<dyn Fn(Update) + Send + Sync>;

pub struct LibraryService {
    jobs: Sender<Job>,
    writes: Writes,
}

impl LibraryService {
    /// The library is pruned to `folders` at startup, or kept as is for
    /// `None` ([`Store::startup_folders`](crate::api::preferences::Store::startup_folders)).
    /// `thumbnail_dir`, if any, is cleared of stale covers after the startup
    /// scan, which `startup_scan` picks the mode of. Each folder is
    /// rescanned [`RESCAN_EVERY`] after its last scan of the whole folder,
    /// by the wall clock `now` (`SystemTime::now` outside tests). Watched changes are sent
    /// `publish_delay` after the first of them, unless a job sends them first.
    /// A scan that doesn't come back from its folder within `stall_deadline`
    /// is set aside. Folders are watched with `watch`, and probed and
    /// resolved for scanning with `resolve`.
    /// `notify` is called on the library thread, and with scan progress on
    /// the scan thread.
    #[expect(
        clippy::too_many_arguments,
        reason = "tests swap in the clock, the delays, the watcher, and the probe"
    )]
    pub fn start(
        db_path: PathBuf,
        folders: Option<Vec<PathBuf>>,
        thumbnail_dir: Option<PathBuf>,
        startup_scan: StartupScan,
        publish_delay: Duration,
        stall_deadline: Duration,
        now: impl Fn() -> SystemTime + Send + 'static,
        watch: Watch,
        resolve: Resolve,
        notify: impl Fn(Update) + Send + Sync + 'static,
    ) -> Self {
        let (jobs, rx) = mpsc::channel();
        let writes = Writes::default();
        let coordinator = Coordinator {
            library: None,
            db_path,
            folders: Vec::new(),
            thumbnail_dir,
            startup_scan,
            publish_delay,
            stall_deadline,
            now: Box::new(now),
            watch,
            resolve,
            rescans: HashMap::new(),
            watching: HashMap::new(),
            setups: 0,
            reach: HashMap::new(),
            probes: 0,
            prune_due: false,
            queue: Vec::new(),
            scans: 0,
            running: None,
            abandoned: HashMap::new(),
            waiting: 0,
            thumbnails_pruned: false,
            jobs: jobs.clone(),
            writes: writes.clone(),
            notify: Arc::new(notify),
            left_out: Arc::default(),
            publish_due: None,
        };
        let spawned = std::thread::Builder::new()
            .name("lune-library".into())
            .spawn(move || coordinator.run(folders, rx));
        if let Err(err) = spawned {
            tracing::error!(%err, "could not start the library thread");
            writes.close();
        }
        Self { jobs, writes }
    }

    pub fn send(&self, job: Job) {
        let _ = self.jobs.send(job);
    }

    /// Where the library's writes go, for the saves of the queue and the
    /// playlists.
    pub fn writes(&self) -> Writes {
        self.writes.clone()
    }
}

/// A folder's watch, set up once per folder.
enum Watching {
    /// Set up on a thread of its own, which sends a [`WatchSetup`] with
    /// this id. A setup whose id isn't its folder's is dropped.
    SettingUp(u64),
    /// Watching stops when it is dropped.
    Watched { _watcher: FolderWatcher },
    /// Tried again before the folder's next scan, if it is there then.
    Unwatched,
}

/// What a folder's probes found. Only probes read the folder, each on a
/// thread of its own, as a call into a network share that stopped answering
/// can block for good.
#[derive(Default)]
struct Reach {
    /// The probe running: its id, and when it started.
    probing: Option<(u64, Instant)>,
    /// When the last probe answered, and whether it found the folder.
    answered: Option<(Instant, bool)>,
    /// Where the folder's links led when a probe last found it.
    resolved: Option<PathBuf>,
}

impl Reach {
    fn overdue(&self, now: Instant) -> bool {
        self.probing
            .is_some_and(|(_, started)| now.duration_since(started) >= PROBE_DEADLINE)
    }

    /// Found by a probe that answered within [`PROBE_DEADLINE`].
    fn fresh(&self, now: Instant) -> bool {
        matches!(self.answered, Some((at, true)) if now.duration_since(at) < PROBE_DEADLINE)
    }

    fn found(&self) -> bool {
        self.probing.is_none() && matches!(self.answered, Some((_, true)))
    }
}

/// A directory to scan, inside the library folder `folder`.
#[derive(Debug, Clone)]
struct Scan {
    dir: PathBuf,
    folder: PathBuf,
    mode: ScanMode,
    /// Asked for only by the watchers, so a change it finds is sent
    /// `publish_delay` later, with the next ones.
    watched: bool,
}

struct Running {
    id: u64,
    scan: Scan,
    stop: Arc<AtomicBool>,
    alive: Arc<Alive>,
}

/// When a running scan last came back from its folder, or `None` while it
/// waits for the writer, which doesn't count against it.
struct Alive(Mutex<Option<Instant>>);

impl Alive {
    fn new() -> Self {
        Self(Mutex::new(Some(Instant::now())))
    }

    fn beat(&self) {
        self.set(Some(Instant::now()));
    }

    fn writing(&self) {
        self.set(None);
    }

    fn set(&self, at: Option<Instant>) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = at;
    }

    fn last(&self) -> Option<Instant> {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

struct Coordinator {
    /// Read-only: the writer writes.
    library: Option<Library>,
    db_path: PathBuf,
    folders: Vec<PathBuf>,
    thumbnail_dir: Option<PathBuf>,
    startup_scan: StartupScan,
    publish_delay: Duration,
    stall_deadline: Duration,
    now: Box<dyn Fn() -> SystemTime + Send>,
    watch: Watch,
    resolve: Resolve,
    /// When each folder is due its periodic rescan: [`RESCAN_EVERY`] after
    /// its last scan of the whole folder.
    rescans: HashMap<PathBuf, SystemTime>,
    watching: HashMap<PathBuf, Watching>,
    setups: u64,
    reach: HashMap<PathBuf, Reach>,
    probes: u64,
    /// A prune waits for the folders' probes.
    prune_due: bool,
    /// What to scan after the running scan, with none inside another.
    queue: Vec<Scan>,
    scans: u64,
    running: Option<Running>,
    /// The folders of scans set aside whose threads haven't ended, by scan
    /// id. Such a folder isn't scanned again until its thread ends, so a
    /// share that stopped answering holds one thread at most.
    abandoned: HashMap<u64, PathBuf>,
    /// Writes sent whose answer hasn't come back.
    waiting: usize,
    thumbnails_pruned: bool,
    jobs: Sender<Job>,
    writes: Writes,
    notify: Notify,
    /// What the scans saw but didn't add, as [`Update::LeftOut`] sends it.
    left_out: Arc<Vec<LeftOut>>,
    /// When watched changes not sent yet are sent.
    publish_due: Option<Instant>,
}

impl Coordinator {
    fn run(mut self, folders: Option<Vec<PathBuf>>, jobs: Receiver<Job>) {
        self.startup(folders);
        loop {
            if self.publish_due.is_some_and(|due| due <= Instant::now()) {
                self.publish_library();
                self.status_idle();
            }
            if self.queue_due_rescans() {
                self.dispatch();
                self.status_idle();
            }
            let now = (self.now)();
            let wait = self
                .rescans
                .values()
                .filter_map(|&at| rescan_wait(at, now))
                .min()
                .unwrap_or(MAX_WAIT);
            let probe_deadlines = self
                .reach
                .values()
                .filter_map(|reach| reach.probing)
                .map(|(_, started)| started + PROBE_DEADLINE);
            let wait = iter::once(self.publish_due)
                .flatten()
                .chain(probe_deadlines)
                .filter_map(|due| due.checked_duration_since(Instant::now()))
                .fold(wait, Duration::min);
            // Not filtered like the others when it has passed: a stalled
            // scan is set aside below, so it can't come around again.
            let wait = self
                .stall_due()
                .map(|due| due.saturating_duration_since(Instant::now()))
                .map_or(wait, |stall| wait.min(stall));
            match jobs.recv_timeout(wait) {
                Ok(job) => {
                    self.handle(job);
                    self.queue_due_rescans();
                }
                // A probe may be overdue now.
                Err(RecvTimeoutError::Timeout) => self.try_prune(),
                Err(RecvTimeoutError::Disconnected) => return,
            }
            self.abandon_stalled();
            self.dispatch();
            self.status_idle();
        }
    }

    /// Queues the folders due their periodic rescan. Returns whether any were.
    fn queue_due_rescans(&mut self) -> bool {
        let now = (self.now)();
        let due: Vec<PathBuf> = self
            .rescans
            .iter()
            .filter(|&(_, &at)| rescan_wait(at, now).is_none())
            .map(|(folder, _)| folder.clone())
            .collect();
        for folder in &due {
            self.rescans.insert(folder.clone(), now + RESCAN_EVERY);
            self.enqueue(folder, folder, ScanMode::Quick, false);
        }
        !due.is_empty()
    }

    fn handle(&mut self, job: Job) {
        match job {
            Job::AddFolder(folder) => self.add_folder(folder),
            Job::RemoveFolder(folder) => self.remove_folder(&folder),
            Job::RescanAll => {
                for folder in self.folders.clone() {
                    if !self.running_thorough(&folder) {
                        self.enqueue(&folder, &folder, ScanMode::Thorough, false);
                    }
                }
            }
            // Thorough: a watched change may be a file rewritten in place,
            // which leaves its directory's mtime alone.
            Job::Rescan { folder, dirs } => {
                for dir in dirs {
                    self.enqueue(&folder, &dir, ScanMode::Thorough, true);
                }
            }
            Job::ForgetMissing(ids) => self.send_write(Write::ForgetMissing(Some(ids))),
            Job::ForgetAllMissing => self.send_write(Write::ForgetMissing(None)),
            Job::Watched(setup) => self.watched(setup),
            Job::Probed(probe) => self.probed(probe),
            Job::Scanned { id, result, took } => self.scanned(id, result, took),
            Job::Pruned(pruned) => {
                self.waiting -= 1;
                match pruned {
                    Ok(removed) => {
                        if self.deleted(removed.unwrap_or_default()) || self.publish_due.is_some() {
                            self.publish_library();
                        }
                    }
                    Err(err) => self.error(format!("Could not update the library: {err}")),
                }
            }
            Job::Forgot(forgot) => {
                self.waiting -= 1;
                match forgot {
                    Ok(deleted) => {
                        let deleted = self.deleted(deleted);
                        if self.publish_due.is_some() {
                            self.publish_library();
                        } else if deleted {
                            self.publish_missing();
                        }
                    }
                    Err(err) => {
                        self.error(format!("Could not remove the unavailable tracks: {err}"));
                    }
                }
            }
            Job::Recorded(recorded) => {
                self.waiting -= 1;
                match recorded {
                    Ok(()) => self.publish_folders(),
                    Err(err) => tracing::warn!(%err, "could not record the scan"),
                }
            }
            Job::Abandoned => self.waiting -= 1,
            Job::WriterClosed => self.writer_closed(),
        }
    }

    /// Stops scanning, and stops waiting for the writes the writer dropped.
    fn writer_closed(&mut self) {
        self.waiting = 0;
        self.queue.clear();
        if let Some(running) = &self.running {
            running.stop.store(true, Ordering::Relaxed);
        }
        self.error(
            "The library can no longer be saved. Restart Lune to save changes again.".to_owned(),
        );
    }

    /// Sends a write the writer answers with a job.
    fn send_write(&mut self, write: Write) {
        if self.library.is_some() && !self.writes.is_closed() {
            self.waiting += 1;
            self.writes.send(write);
        }
    }

    /// Says the thread is idle once nothing is scanning, queued, waiting
    /// for the writer, or still to be sent; or that watching is still being
    /// set up.
    fn status_idle(&mut self) {
        if self.running.is_some()
            || !self.queue.is_empty()
            || self.waiting > 0
            || self.prune_due
            || self.publish_due.is_some()
        {
            return;
        }
        if !self.thumbnails_pruned {
            self.thumbnails_pruned = true;
            self.prune_thumbnails();
        }
        let setting_up = self
            .watching
            .iter()
            .find(|(_, watching)| matches!(watching, Watching::SettingUp(_)));
        (self.notify)(Update::Status(
            setting_up.map(|(folder, _)| watch_status(folder)),
        ));
    }

    fn startup(&mut self, folders: Option<Vec<PathBuf>>) {
        let opened = Library::open(&self.db_path).and_then(|library| {
            let catalog = Catalog::new(library.track_list()?);
            let queue = library.load_queue()?;
            let playlists = SavedPlaylists {
                playlists: library.playlists()?,
                unused_id: library.unused_list_id()?,
            };
            let reader = Library::open_read_only(&self.db_path)?;
            Ok((library, reader, catalog, queue, playlists))
        });
        match opened {
            Ok((library, reader, catalog, queue, playlists)) => {
                tracing::info!(
                    tracks = catalog.len(),
                    queued = queue.len(),
                    playlists = playlists.playlists.len(),
                    "library loaded"
                );
                writer::spawn(library, self.writes.clone(), self.jobs.clone());
                self.library = Some(reader);
                (self.notify)(Update::Loaded(catalog, queue, Some(playlists)));
                self.publish_missing();
            }
            Err(err) => {
                self.writes.close();
                self.error(format!(
                    "Could not open the library at {}: {err}. To start a new library, quit Lune and move that file away.",
                    self.db_path.display()
                ));
                (self.notify)(Update::Loaded(
                    Catalog::new(Vec::new()),
                    Queue::default(),
                    None,
                ));
            }
        }

        if let Some(folders) = folders {
            self.folders = folders;
            self.prune_due = true;
        }
        self.publish_folders();
        if self.library.is_none() {
            self.prune_due = false;
            (self.notify)(Update::Status(None));
            return;
        }
        let due = (self.now)() + RESCAN_EVERY;
        for folder in self.folders.clone() {
            self.rescans.insert(folder.clone(), due);
            self.reach.insert(folder.clone(), Reach::default());
            self.probe(&folder);
            self.start_watching(folder);
        }
        self.send_folders();
        for (folder, mode) in self.startup_modes() {
            self.enqueue(&folder, &folder, mode, false);
        }
        self.try_prune();
        self.dispatch();
        self.status_idle();
    }

    /// Each folder with how it is scanned at startup. Only a thorough scan
    /// sees files retagged in place while the app was closed, since that
    /// leaves their directories' mtimes alone.
    fn startup_modes(&self) -> Vec<(PathBuf, ScanMode)> {
        let StartupScan {
            mode,
            thorough_every,
        } = self.startup_scan;
        let folders = self.folders.clone();
        let (ScanMode::Quick, Some(every), Some(library)) = (mode, thorough_every, &self.library)
        else {
            return folders.into_iter().map(|folder| (folder, mode)).collect();
        };
        let scans = library.folder_scans(&folders).unwrap_or_else(|err| {
            tracing::warn!(%err, "could not read when the folders last had a thorough scan");
            vec![None; folders.len()]
        });
        let now = (self.now)();
        folders
            .into_iter()
            .zip(scans)
            .map(|(folder, scan)| {
                let mode = if thorough_due(scan, now, every) {
                    ScanMode::Thorough
                } else {
                    ScanMode::Quick
                };
                (folder, mode)
            })
            .collect()
    }

    fn prune_thumbnails(&self) {
        let (Some(library), Some(dir)) = (&self.library, &self.thumbnail_dir) else {
            return;
        };
        match library.prune_thumbnails(dir) {
            Ok(0) => {}
            Ok(removed) => tracing::info!(
                removed,
                "deleted thumbnails of covers no longer in the library"
            ),
            Err(err) => tracing::warn!(%err, "could not prune the thumbnail cache"),
        }
    }

    fn add_folder(&mut self, folder: PathBuf) {
        if !lune_core::add_folder(&mut self.folders, folder.clone()) {
            return;
        }
        self.forget_removed();
        self.publish_folders();
        self.reach.insert(folder.clone(), Reach::default());
        self.probe(&folder);
        self.send_folders();
        self.rescans
            .insert(folder.clone(), (self.now)() + RESCAN_EVERY);
        self.start_watching(folder.clone());
        // A folder that replaced folders inside it rescans them too; that's
        // incremental, so it's cheap.
        self.enqueue(&folder, &folder, ScanMode::Quick, false);
    }

    fn remove_folder(&mut self, folder: &Path) {
        if !lune_core::remove_folder(&mut self.folders, folder) {
            return;
        }
        // By resolved path, as a folder that is a link can lead into another
        // folder, whose files stay listed.
        let roots = self.roots();
        let kept: Vec<LeftOut> = self
            .left_out
            .iter()
            .filter(|file| roots.iter().any(|root| file.path.starts_with(root)))
            .cloned()
            .collect();
        if kept.len() != self.left_out.len() {
            self.left_out = Arc::new(kept);
            self.publish_left_out();
        }
        self.publish_folders();
        self.forget_removed();
        // After the scan writes already sent, so none of them adds back
        // what the prune removes.
        self.send_folders();
        self.prune_due = true;
        self.try_prune();
    }

    /// The roots the folders' scans write under: each folder as configured,
    /// and where its links led when a probe last found it.
    fn roots(&self) -> Vec<PathBuf> {
        self.folders
            .iter()
            .flat_map(|folder| {
                let resolved = self.reach.get(folder).and_then(|r| r.resolved.clone());
                iter::once(folder.clone()).chain(resolved)
            })
            .collect()
    }

    fn send_folders(&self) {
        self.writes.send(Write::Folders {
            folders: self.folders.clone(),
            roots: self.roots(),
        });
    }

    /// Sends the prune that is due once no folder's probe is still within
    /// its deadline. It removes nothing unless every folder was found.
    fn try_prune(&mut self) {
        let now = Instant::now();
        let answering = |folder: &PathBuf| {
            self.reach
                .get(folder)
                .is_some_and(|reach| reach.probing.is_some() && !reach.overdue(now))
        };
        if !self.prune_due || self.folders.iter().any(answering) {
            return;
        }
        self.prune_due = false;
        let missing = self
            .folders
            .iter()
            .find(|folder| !self.reach.get(*folder).is_some_and(Reach::found));
        let roots = match missing {
            Some(folder) => {
                tracing::warn!(
                    folder = %folder.display(),
                    "folder unavailable or not answering; nothing pruned"
                );
                None
            }
            None => Some(self.roots()),
        };
        self.send_write(Write::Prune(roots));
    }

    /// Resolves `folder` on a thread of its own, unless a probe of it is
    /// running.
    fn probe(&mut self, folder: &Path) {
        if self
            .reach
            .get(folder)
            .is_none_or(|reach| reach.probing.is_some())
        {
            return;
        }
        self.probes += 1;
        let id = self.probes;
        let (resolve, jobs) = (Arc::clone(&self.resolve), self.jobs.clone());
        let probed = folder.to_path_buf();
        let spawned = std::thread::Builder::new()
            .name("lune-probe".into())
            .spawn(move || {
                let result = resolve(&probed);
                let _ = jobs.send(Job::Probed(Probe {
                    folder: probed,
                    id,
                    result,
                }));
            });
        let Some(reach) = self.reach.get_mut(folder) else {
            return;
        };
        match spawned {
            Ok(_) => reach.probing = Some((id, Instant::now())),
            Err(err) => {
                tracing::warn!(%err, folder = %folder.display(), "could not probe folder");
                reach.answered = Some((Instant::now(), false));
            }
        }
    }

    fn probed(&mut self, probe: Probe) {
        let Some(reach) = self.reach.get_mut(&probe.folder) else {
            return;
        };
        // A probe of a removed folder, or one the folder was added again
        // after, is dropped.
        if !matches!(reach.probing, Some((id, _)) if id == probe.id) {
            return;
        }
        reach.probing = None;
        let found = probe.result.is_ok();
        reach.answered = Some((Instant::now(), found));
        match probe.result {
            Ok(resolved) => {
                reach.resolved = Some(resolved);
                self.send_folders();
            }
            // A folder that is gone (e.g. an unmounted drive) keeps its
            // tracks until it is removed from the list.
            Err(err) => {
                tracing::warn!(%err, folder = %probe.folder.display(), "folder unavailable");
                self.queue.retain(|scan| scan.folder != probe.folder);
            }
        }
        self.try_prune();
    }

    /// Stops watching, queueing, and scanning folders no longer listed.
    fn forget_removed(&mut self) {
        let folders = &self.folders;
        self.rescans.retain(|folder, _| folders.contains(folder));
        self.watching.retain(|folder, _| folders.contains(folder));
        self.reach.retain(|folder, _| folders.contains(folder));
        self.queue.retain(|scan| folders.contains(&scan.folder));
        if self
            .running
            .as_ref()
            .is_some_and(|running| !folders.contains(&running.scan.folder))
        {
            self.abandon();
        }
    }

    fn publish_folders(&self) {
        let folders = &self.folders;
        let scans = match &self.library {
            Some(library) => library.folder_scans(folders).unwrap_or_else(|err| {
                tracing::warn!(%err, "could not read when the folders were last scanned");
                vec![None; folders.len()]
            }),
            None => vec![None; folders.len()],
        };
        let folders = folders
            .iter()
            .zip(scans)
            .map(|(path, scan)| Folder {
                path: path.clone(),
                scan,
            })
            .collect();
        (self.notify)(Update::Folders(folders));
    }

    fn publish_left_out(&self) {
        (self.notify)(Update::LeftOut(Arc::clone(&self.left_out)));
    }

    /// Sends `ids`, if any, as [`Update::Deleted`]. Returns whether there were.
    fn deleted(&self, ids: Vec<i64>) -> bool {
        if ids.is_empty() {
            return false;
        }
        (self.notify)(Update::Deleted(ids));
        true
    }

    fn start_watching(&mut self, folder: PathBuf) {
        // Watching walks every directory on Linux, which takes minutes on a
        // large network share and can't be stopped midway, so it runs on a
        // thread of its own, and a folder removed meanwhile drops it once it
        // is done.
        (self.notify)(Update::Status(Some(watch_status(&folder))));
        self.setups += 1;
        let id = self.setups;
        let (watch, jobs) = (Arc::clone(&self.watch), self.jobs.clone());
        let watched = folder.clone();
        let spawned = std::thread::Builder::new()
            .name("lune-watch-setup".into())
            .spawn(move || {
                let result = watch(&watched, jobs.clone());
                let _ = jobs.send(Job::Watched(WatchSetup {
                    folder: watched,
                    id,
                    result,
                }));
            });
        let watching = match spawned {
            Ok(_) => Watching::SettingUp(id),
            Err(err) => {
                tracing::warn!(%err, folder = %folder.display(), "could not start watching");
                Watching::Unwatched
            }
        };
        self.watching.insert(folder, watching);
    }

    fn watched(&mut self, setup: WatchSetup) {
        let current = matches!(
            self.watching.get(&setup.folder),
            Some(Watching::SettingUp(id)) if *id == setup.id
        );
        // Dropping the watcher of a removed folder stops it.
        if !current {
            return;
        }
        match setup.result {
            Ok(watcher) => {
                self.watching.insert(
                    setup.folder.clone(),
                    Watching::Watched { _watcher: watcher },
                );
                // A change in a directory scanned before its watch was added
                // was seen by neither.
                self.enqueue(&setup.folder, &setup.folder, ScanMode::Quick, true);
            }
            Err(err) => {
                tracing::warn!(%err, folder = %setup.folder.display(), "not watching folder");
                self.watching.insert(setup.folder, Watching::Unwatched);
            }
        }
    }

    fn running_thorough(&self, folder: &Path) -> bool {
        self.running.as_ref().is_some_and(|running| {
            running.scan.dir == folder && running.scan.mode == ScanMode::Thorough
        })
    }

    /// Queues a scan of `dir`, inside the library folder `folder`, merged
    /// with a queued one that covers it or that it covers. A directory
    /// covering a thorough one is scanned thoroughly.
    fn enqueue(&mut self, folder: &Path, dir: &Path, mode: ScanMode, watched: bool) {
        if self.library.is_none()
            || self.writes.is_closed()
            || !self.folders.iter().any(|f| f == folder)
        {
            return;
        }
        let (folder, dir) = (folder.to_path_buf(), dir.to_path_buf());
        if let Some(queued) = self.queue.iter_mut().find(|q| dir.starts_with(&q.dir)) {
            if mode == ScanMode::Thorough {
                queued.mode = mode;
            }
            queued.watched &= watched;
            return;
        }
        let mut scan = Scan {
            dir,
            folder,
            mode,
            watched,
        };
        self.queue.retain(|queued| {
            let covered = queued.dir.starts_with(&scan.dir);
            if covered {
                if queued.mode == ScanMode::Thorough {
                    scan.mode = ScanMode::Thorough;
                }
                scan.watched &= queued.watched;
            }
            !covered
        });
        self.queue.push(scan);
    }

    /// Starts the first queued scan whose folder a probe just found, unless
    /// a scan is running or a write or prune is waiting: a scan reads the
    /// library as it starts, and a prune still to come would remove tracks
    /// it then takes as known. Otherwise probes the queued folders, so a
    /// share that stopped answering holds only its own scans. A folder
    /// whose abandoned scan hasn't ended waits for it.
    fn dispatch(&mut self) {
        if self.running.is_some() || self.waiting > 0 || self.prune_due || self.queue.is_empty() {
            return;
        }
        let now = Instant::now();
        let held = |abandoned: &HashMap<u64, PathBuf>, folder: &PathBuf| {
            abandoned.values().any(|f| f == folder)
        };
        let Some(next) = self.queue.iter().position(|scan| {
            !held(&self.abandoned, &scan.folder)
                && self.reach.get(&scan.folder).is_some_and(|r| r.fresh(now))
        }) else {
            let folders: Vec<PathBuf> = self.queue.iter().map(|s| s.folder.clone()).collect();
            for folder in &folders {
                if !held(&self.abandoned, folder) {
                    self.probe(folder);
                }
            }
            let waiting_for = folders.iter().find(|folder| {
                held(&self.abandoned, folder)
                    || self.reach.get(*folder).is_some_and(|r| r.overdue(now))
            });
            if let Some(folder) = waiting_for {
                (self.notify)(Update::Status(Some(format!(
                    "Waiting for {}",
                    folder.display()
                ))));
            }
            return;
        };
        let scan = self.queue.remove(next);
        if matches!(self.watching.get(&scan.folder), Some(Watching::Unwatched)) {
            self.start_watching(scan.folder.clone());
        }
        self.start_scan(scan);
    }

    fn start_scan(&mut self, scan: Scan) {
        self.scans += 1;
        let id = self.scans;
        let stop = Arc::new(AtomicBool::new(false));
        let alive = Arc::new(Alive::new());
        let thread = ScanThread {
            id,
            scan: scan.clone(),
            stop: Arc::clone(&stop),
            alive: Arc::clone(&alive),
            writing: Cell::default(),
            writes: self.writes.clone(),
            resolve: Arc::clone(&self.resolve),
            notify: Arc::clone(&self.notify),
        };
        let (db_path, jobs) = (self.db_path.clone(), self.jobs.clone());
        let spawned = std::thread::Builder::new()
            .name("lune-scan".into())
            .spawn(move || {
                let started = Instant::now();
                let result =
                    Library::open_read_only(&db_path).and_then(|library| thread.run(&library));
                let took = started.elapsed().saturating_sub(thread.writing.get());
                let _ = jobs.send(Job::Scanned { id, result, took });
            });
        match spawned {
            Ok(_) => {
                self.running = Some(Running {
                    id,
                    scan,
                    stop,
                    alive,
                });
            }
            Err(err) => tracing::error!(%err, dir = %scan.dir.display(), "could not start a scan"),
        }
    }

    /// When the running scan is set aside unless it comes back from its
    /// folder first; `None` while it waits for the writer.
    fn stall_due(&self) -> Option<Instant> {
        let last = self.running.as_ref()?.alive.last()?;
        Some(last + self.stall_deadline)
    }

    /// Sets the running scan aside if it has stalled, and queues it again
    /// for when its folder answers.
    fn abandon_stalled(&mut self) {
        if !self.stall_due().is_some_and(|due| due <= Instant::now()) {
            return;
        }
        let Some(scan) = self.abandon() else {
            return;
        };
        tracing::warn!(dir = %scan.dir.display(), "scan stopped answering; set aside");
        if let Some(reach) = self.reach.get_mut(&scan.folder) {
            reach.answered = None;
        }
        self.enqueue(&scan.folder, &scan.dir, scan.mode, scan.watched);
    }

    /// Stops waiting for the running scan, whose thread may be stuck in a
    /// call into its folder that can't be interrupted. The writer refuses
    /// its writes before the next scan starts.
    fn abandon(&mut self) -> Option<Scan> {
        let Running { id, scan, stop, .. } = self.running.take()?;
        stop.store(true, Ordering::Relaxed);
        self.abandoned.insert(id, scan.folder.clone());
        self.send_write(Write::Abandon(id));
        Some(scan)
    }

    fn scanned(&mut self, id: u64, scanned: lune_core::Result<ScanReport>, took: Duration) {
        if self.abandoned.remove(&id).is_some() {
            return;
        }
        let Some(Running { scan, .. }) = self.running.take_if(|running| running.id == id) else {
            return;
        };
        if scan.dir == scan.folder {
            self.rescans
                .insert(scan.folder.clone(), (self.now)() + RESCAN_EVERY);
        }
        let report = match scanned {
            Ok(report) => report,
            // A folder that is gone (e.g. an unmounted drive) keeps its
            // tracks until it is removed from the list.
            Err(err) => {
                tracing::warn!(%err, dir = %scan.dir.display(), "could not scan");
                return;
            }
        };
        let changed = library_changed(&report);
        if merge_left_out(&mut self.left_out, report) {
            self.publish_left_out();
        }
        if scan.dir == scan.folder {
            tracing::info!(
                folder = %scan.folder.display(),
                mode = ?scan.mode,
                scan_time = ?took,
                "folder scanned"
            );
            self.send_write(Write::RecordScan {
                folder: scan.folder,
                at: (self.now)(),
                mode: scan.mode,
                took,
            });
        }
        if changed && scan.watched {
            self.publish_due
                .get_or_insert_with(|| Instant::now() + self.publish_delay);
        } else if changed || (!scan.watched && self.publish_due.is_some()) {
            self.publish_library();
        }
    }

    fn publish_library(&mut self) {
        self.publish_due = None;
        let Some(library) = &self.library else {
            return;
        };
        match library.track_list() {
            Ok(tracks) => (self.notify)(Update::Library(Catalog::new(tracks))),
            Err(err) => self.error(format!("Could not read the library: {err}")),
        }
        self.publish_missing();
    }

    fn publish_missing(&self) {
        let Some(library) = &self.library else {
            return;
        };
        match library.missing_tracks() {
            Ok(tracks) => (self.notify)(Update::Missing(tracks)),
            Err(err) => self.error(format!("Could not read the unavailable tracks: {err}")),
        }
    }

    fn error(&self, message: String) {
        tracing::error!("{message}");
        (self.notify)(Update::Error(message));
    }
}

/// A scan, run on a thread of its own.
struct ScanThread {
    id: u64,
    scan: Scan,
    stop: Arc<AtomicBool>,
    alive: Arc<Alive>,
    /// Time from sending each write to the writer to its reply.
    writing: Cell<Duration>,
    writes: Writes,
    resolve: Resolve,
    notify: Notify,
}

impl ScanThread {
    /// Each time the scan asks whether to stop, it has just come back from
    /// its folder, which counts as [`Alive`].
    fn run(&self, library: &Library) -> lune_core::Result<ScanReport> {
        let scan = &self.scan;
        let dir = existing_ancestor(&scan.dir, &scan.folder, &self.resolve)
            .ok_or_else(|| CoreError::NotADirectory(scan.dir.clone()))?;
        let name = dir.display().to_string();
        let stopped = || self.stop.load(Ordering::Relaxed);
        // A scan set aside says nothing more, as another may be running.
        let notify = |update| {
            if !stopped() {
                (self.notify)(update);
            }
        };
        notify(Update::Status(Some(format!(
            "Scanning {name} (1/2): checking folders"
        ))));
        let mut last_sent: Option<(Instant, Discriminant<ScanProgress>)> = None;
        library.scan_to(
            &dir,
            scan.mode,
            |progress| {
                let now = Instant::now();
                let phase = mem::discriminant(&progress);
                // A new phase is sent at once, so the total to read shows up.
                if last_sent.is_some_and(|(sent, last_phase)| {
                    last_phase == phase && now.duration_since(sent) < PROGRESS_EVERY
                }) {
                    return;
                }
                last_sent = Some((now, phase));
                notify(Update::Status(Some(progress_status(&name, progress))));
            },
            || {
                self.alive.beat();
                stopped()
            },
            |write| {
                self.alive.writing();
                let sent = Instant::now();
                let (reply, replied) = mpsc::channel();
                self.writes.send(Write::Scan {
                    scan: self.id,
                    write,
                    reply,
                });
                let applied = replied.recv().unwrap_or(Err(CoreError::Closed));
                self.writing.set(self.writing.get() + sent.elapsed());
                self.alive.beat();
                applied
            },
        )
    }
}

/// The nearest existing directory at or above `dir` still inside `folder`,
/// as configured or with links resolved by `resolve`, so a deleted folder's
/// tracks are removed by scanning its parent. `None` when `dir` isn't
/// inside it, or it is gone.
fn existing_ancestor(dir: &Path, folder: &Path, resolve: &Resolve) -> Option<PathBuf> {
    let resolved = resolve(folder).ok();
    let root = iter::once(folder)
        .chain(resolved.as_deref())
        .find(|root| dir.starts_with(root))?;
    dir.ancestors()
        .take_while(|a| a.starts_with(root))
        .find(|a| a.is_dir())
        .map(Path::to_path_buf)
}

/// Replaces what `left_out` has under the report's root with what the scan
/// found, keeping it in path order. Returns whether that changed it; if not,
/// it is left as it was, still shared.
///
/// Links, non-UTF-8 names, files in a codec that can't be played, and anything
/// under a non-UTF-8 directory stand if
/// a quick scan didn't reach them. It reaches the subdirectories of one it
/// skips by their rows, and only a directory whose path is valid UTF-8 has
/// one, so they stand if the nearest such directory above them was skipped.
/// Other files are always reached (see [`ScanReport::dirs_skipped`]).
fn merge_left_out(left_out: &mut Arc<Vec<LeftOut>>, report: ScanReport) -> bool {
    let stands = |file: &LeftOut| {
        if !file.path.starts_with(&report.root) {
            return true;
        }
        let skippable = matches!(
            file.reason,
            LeftOutReason::Link | LeftOutReason::NonUtf8Name | LeftOutReason::UnsupportedCodec(_)
        ) || file.path.to_str().is_none();
        skippable
            && file
                .path
                .ancestors()
                .skip(1)
                .find(|dir| dir.to_str().is_some())
                .is_some_and(|dir| report.dirs_skipped.contains(dir))
    };
    let mut merged: Vec<LeftOut> = left_out.iter().filter(|f| stands(f)).cloned().collect();
    merged.extend(report.left_out);
    merged.sort_by(|a, b| a.path.cmp(&b.path));
    let changed = merged != **left_out;
    if changed {
        *left_out = Arc::new(merged);
    }
    changed
}

/// What `files` are, counted by why they weren't added, if any.
pub fn left_out_summary(files: &[LeftOut]) -> Option<String> {
    let counts = LeftOutCounts::of(files);
    let parts: Vec<String> = [
        (
            counts.tags,
            "file whose tags couldn't be read",
            "files whose tags couldn't be read",
        ),
        (
            counts.links,
            "linked file (links aren't followed)",
            "linked files (links aren't followed)",
        ),
        (
            counts.non_utf8_names,
            "file whose name isn't valid UTF-8",
            "files whose names aren't valid UTF-8",
        ),
        (
            counts.unreadable,
            "file or folder that couldn't be opened",
            "files or folders that couldn't be opened",
        ),
        (
            counts.unsupported_codecs,
            "file in a format that can't be played",
            "files in formats that can't be played",
        ),
    ]
    .into_iter()
    .filter(|&(count, ..)| count > 0)
    .map(|(count, one, many)| format!("{count} {}", if count == 1 { one } else { many }))
    .collect();
    let list = match parts.as_slice() {
        [] => return None,
        [one] => one.clone(),
        [first, second] => format!("{first} and {second}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    };
    Some(format!("Not added: {list}."))
}

fn library_changed(report: &ScanReport) -> bool {
    report.added + report.updated + report.missing + report.restored + report.dated + report.removed
        > 0
}

fn progress_status(folder: &str, progress: ScanProgress) -> String {
    match progress {
        ScanProgress::Listing { dirs, files } => {
            let s = if files == 1 { "" } else { "s" };
            format!(
                "Scanning {folder} (1/2): checking folders, {dirs} so far, \
                 {files} new or changed file{s}"
            )
        }
        ScanProgress::Reading { done, total } => {
            format!("Scanning {folder} (2/2): reading tags, {done} of {total}")
        }
    }
}

fn watch_status(folder: &Path) -> String {
    format!("Preparing to watch {} for changes", folder.display())
}

/// How long to wait for a rescan due at `due`, or `None` if it is due now.
fn rescan_wait(due: SystemTime, now: SystemTime) -> Option<Duration> {
    match due.duration_since(now) {
        Ok(left) if !left.is_zero() => Some(left.min(MAX_WAIT)),
        _ => None,
    }
}

/// Whether a folder last scanned as `scan` says is due a thorough scan at
/// `now`. One recorded in the future or before 1970, by a clock set wrong,
/// is due.
fn thorough_due(scan: Option<FolderScan>, now: SystemTime, every: Duration) -> bool {
    let Some(ns) = scan.and_then(|scan| scan.thorough_ns) else {
        return true;
    };
    let Some(at) = u64::try_from(ns)
        .ok()
        .and_then(|ns| UNIX_EPOCH.checked_add(Duration::from_nanos(ns)))
    else {
        return true;
    };
    !now.duration_since(at).is_ok_and(|age| age < every)
}

#[cfg(test)]
#[path = "../tests/services/library_service_test.rs"]
mod tests;
