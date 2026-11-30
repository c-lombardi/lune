//! Scanning a library folder: [`walk`](mod@walk) lists it, the stored
//! tracks are compared with what it found, [`checkpoint`] keeps the
//! directory mtimes that let a quick scan skip unchanged directories, and
//! [`write`](mod@write) reads the tags of new and changed files. What a scan
//! saves is a series of [`ScanWrite`]s, which [`apply`] saves, on the
//! scanning connection or another.

mod checkpoint;
pub(crate) mod prune;
mod report;
mod walk;
pub(crate) mod write;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

use rusqlite::{Connection, OptionalExtension, Transaction, named_params};

use self::checkpoint::Checkpoints;
pub use self::prune::{FolderScan, tracks_outside};
pub use self::report::{LeftOut, LeftOutCounts, LeftOutReason, ScanMode, ScanProgress, ScanReport};
use self::walk::{Unreadable, Walked, walk};
use self::write::{FoundFile, Touched, read_and_write, refresh_albums};
use crate::db::unix_ns;
use crate::tags::{READER_VERSION, TrackMeta, read_track_meta};
use crate::{CoreError, Result};

/// Scans `root` and brings the DB in line with it. Only files under `root` are
/// added, updated, or marked missing.
///
/// Work is committed as it goes, so a scan that stops early keeps it: tags
/// already read aren't read again, and directories whose files were all
/// saved are skipped by the next quick scan. A directory's stored mtime is
/// only written together with its files and missing marks, as a later quick
/// scan trusts all three.
pub(crate) fn scan(
    conn: &mut Connection,
    root: &Path,
    mode: ScanMode,
    progress: &mut dyn FnMut(ScanProgress),
) -> Result<ScanReport> {
    scan_using(conn, root, mode, read_track_meta, progress)
}

/// [`scan`] with the tag reader as a parameter, so tests can inject tags or failures.
pub(crate) fn scan_using(
    conn: &mut Connection,
    root: &Path,
    mode: ScanMode,
    reader: impl Fn(&Path) -> Result<TrackMeta> + Sync,
    progress: &mut dyn FnMut(ScanProgress),
) -> Result<ScanReport> {
    scan_until(conn, root, mode, reader, progress, &|| false)
}

/// [`scan_using`] that stops soon after `stop` returns true (see
/// [`ScanReport::stopped`]).
pub(crate) fn scan_until(
    conn: &mut Connection,
    root: &Path,
    mode: ScanMode,
    reader: impl Fn(&Path) -> Result<TrackMeta> + Sync,
    progress: &mut dyn FnMut(ScanProgress),
    stop: &dyn Fn() -> bool,
) -> Result<ScanReport> {
    let stored = Stored::read(conn, root)?;
    stored.scan(mode, reader, progress, stop, &mut |write| {
        apply(conn, write)
    })
}

/// [`scan_until`] that reads `conn`, which may be read-only, and hands its
/// writes to `write` in order, for [`apply`] on the connection that writes.
pub(crate) fn scan_to(
    conn: &Connection,
    root: &Path,
    mode: ScanMode,
    progress: &mut dyn FnMut(ScanProgress),
    stop: &dyn Fn() -> bool,
    write: &mut dyn FnMut(ScanWrite) -> Result<ScanApplied>,
) -> Result<ScanReport> {
    Stored::read(conn, root)?.scan(mode, read_track_meta, progress, stop, write)
}

/// What a scan saves, in the order it must be saved.
pub struct ScanWrite(Write);

impl ScanWrite {
    /// Drops what isn't under one of `roots`, the library folders as
    /// configured and with links resolved, such as a scan's writes for a
    /// folder removed while it ran.
    pub fn retain_within(&mut self, roots: &[PathBuf]) {
        let keep = |path: &str| prune::inside(Path::new(path), roots);
        match &mut self.0 {
            Write::Listed {
                marks,
                forget_dirs,
                dirs,
                ..
            } => {
                marks.undated.retain(|(path, _)| keep(path));
                marks.restored.retain(|path| keep(path));
                marks.missing.retain(|path| keep(path));
                forget_dirs.retain(|path| keep(path));
                dirs.retain(|(path, _)| keep(path));
            }
            Write::Read {
                tracks,
                unplayable,
                dirs,
            } => {
                tracks.retain(|(file, _)| keep(&file.path));
                unplayable.retain(|path| keep(path));
                dirs.retain(|(path, _)| keep(path));
            }
        }
    }
}

enum Write {
    /// What the walk found: marks and dates tracks, and replaces the
    /// directory rows under the root.
    Listed {
        marks: Marks,
        missing_ns: i64,
        forget_dirs: Vec<String>,
        dirs: Vec<(String, i64)>,
    },
    /// Tracks whose tags were read, known files that turned out unplayable,
    /// and the directories they finished.
    Read {
        tracks: Vec<(FoundFile, TrackMeta)>,
        unplayable: Vec<String>,
        dirs: Vec<(String, i64)>,
    },
}

/// What a [`ScanWrite`] changed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ScanApplied {
    added: usize,
    updated: usize,
    dated: usize,
    restored: usize,
    missing: usize,
    removed: usize,
}

/// Saves `write` in one transaction.
pub(crate) fn apply(conn: &mut Connection, write: ScanWrite) -> Result<ScanApplied> {
    let tx = conn.transaction()?;
    let mut touched = Touched::default();
    let mut applied = ScanApplied::default();
    match write.0 {
        Write::Listed {
            marks,
            missing_ns,
            forget_dirs,
            dirs,
        } => {
            let gone = mark_tracks(&tx, &marks, missing_ns, &mut touched, &mut applied)?;
            checkpoint::save_dirs(&tx, &forget_dirs, &dirs)?;
            checkpoint::list_again(&tx, &gone)?;
        }
        Write::Read {
            tracks,
            unplayable,
            dirs,
        } => {
            write::save_read(&tx, &tracks, &unplayable, &mut touched, &mut applied)?;
            checkpoint::save_dirs(&tx, &[], &dirs)?;
        }
    }
    refresh_albums(&tx, &touched)?;
    tx.commit()?;
    Ok(applied)
}

/// The rows under a scan's root as it starts.
struct Stored {
    root: PathBuf,
    tracks: HashMap<String, StoredTrack>,
    dirs: HashMap<String, i64>,
}

impl Stored {
    fn read(conn: &Connection, root: &Path) -> Result<Self> {
        let root = resolve_root(root)?;
        let tracks = existing_tracks(conn, &root)?;
        let dirs = checkpoint::stored_dirs(conn, &root, &tracks)?;
        Ok(Self { root, tracks, dirs })
    }

    fn scan(
        self,
        mode: ScanMode,
        reader: impl Fn(&Path) -> Result<TrackMeta> + Sync,
        progress: &mut dyn FnMut(ScanProgress),
        stop: &dyn Fn() -> bool,
        write: &mut dyn FnMut(ScanWrite) -> Result<ScanApplied>,
    ) -> Result<ScanReport> {
        let started = Instant::now();
        let now = SystemTime::now();
        let Self { root, tracks, dirs } = self;
        let mut report = ScanReport {
            root: root.clone(),
            ..ScanReport::default()
        };

        let walked = walk(&root, &dirs, mode, now, &mut report, progress, stop);
        report.walk_time = started.elapsed();
        // A walk cut short didn't see every file, so it can't tell which are missing.
        if walked.stopped {
            report.stopped = true;
            report.total_time = started.elapsed();
            report.log("scan stopped while listing");
            return Ok(report);
        }
        report.listed = true;

        let Walked {
            files,
            unreadable,
            skipped,
            listed,
            ..
        } = walked;
        let Changes { to_read, marks } = compare(files, tracks, &unreadable, &skipped, &mut report);
        let mut checkpoints = Checkpoints::new(&to_read);
        let (forget_dirs, listed) = checkpoints.listed(&dirs, &skipped, listed);
        report.dirs_skipped = skipped;
        let applied = write(ScanWrite(Write::Listed {
            marks,
            missing_ns: unix_ns(now),
            forget_dirs,
            dirs: listed,
        }))?;
        report.count(applied);

        read_and_write(
            to_read,
            &reader,
            &mut checkpoints,
            &mut report,
            progress,
            stop,
            write,
        )?;

        report.total_time = started.elapsed();
        report.log("scan finished");
        Ok(report)
    }
}

fn resolve_root(root: &Path) -> Result<PathBuf> {
    let root = std::fs::canonicalize(root).map_err(|source| CoreError::Io {
        path: root.to_path_buf(),
        source,
    })?;
    if !root.is_dir() {
        return Err(CoreError::NotADirectory(root));
    }
    Ok(root)
}

/// How the files a walk found differ from the stored tracks.
#[derive(Default)]
struct Changes {
    /// New, changed, or stale files, whose tags are read.
    to_read: Vec<FoundFile>,
    marks: Marks,
}

/// Stored tracks that change without their tags being read.
#[derive(Default)]
struct Marks {
    /// Unchanged tracks stored without a date added, with the date to give them.
    undated: Vec<(String, i64)>,
    /// Missing tracks found again, unchanged.
    restored: Vec<String>,
    /// Tracks no longer on disk.
    missing: Vec<String>,
}

fn compare(
    files: Vec<FoundFile>,
    mut known: HashMap<String, StoredTrack>,
    unreadable: &Unreadable,
    skipped: &HashSet<PathBuf>,
    report: &mut ScanReport,
) -> Changes {
    let mut changes = Changes::default();
    let mut found = files.len();
    for mut file in files {
        match known.remove(&file.path) {
            Some(stored)
                if !stored.stale
                    && stored.mtime_ns == file.mtime_ns
                    && stored.size == file.size =>
            {
                if stored.missing_ns.is_some() {
                    changes.marks.restored.push(file.path.clone());
                } else {
                    report.unchanged += 1;
                }
                if !stored.dated {
                    changes
                        .marks
                        .undated
                        .extend(file.added_ns.map(|added| (file.path, added)));
                }
            }
            Some(_) => {
                file.known = true;
                changes.to_read.push(file);
            }
            None => changes.to_read.push(file),
        }
    }
    // Whatever is left in `known` was not seen on disk: it is in a skipped
    // directory, in one that could not be read, or gone.
    for (path, stored) in known {
        let p = Path::new(&path);
        if stored.missing_ns.is_some() || unreadable.covers(p) {
            continue;
        }
        if p.parent().is_some_and(|dir| skipped.contains(dir)) {
            report.unchanged += 1;
            found += 1;
        } else {
            changes.marks.missing.push(path);
        }
    }
    report.files_found = found;
    changes
}

/// Dates the undated tracks and marks the restored and missing ones.
/// Returns the restored ones no longer stored: deleted since the scan read
/// them, while still missing. Their files weren't read, so they are added
/// by the next scan that lists their directories.
fn mark_tracks(
    tx: &Transaction<'_>,
    marks: &Marks,
    missing_ns: i64,
    touched: &mut Touched,
    applied: &mut ScanApplied,
) -> Result<Vec<String>> {
    let mut gone = Vec::new();
    for (path, added_ns) in &marks.undated {
        applied.dated += tx
            .prepare_cached(
                "UPDATE tracks SET added_ns = :added_ns WHERE path = :path AND added_ns IS NULL",
            )?
            .execute(named_params! { ":path": path, ":added_ns": added_ns })?;
    }
    for path in &marks.restored {
        let album: Option<i64> = tx
            .prepare_cached(
                "UPDATE tracks SET missing_ns = NULL WHERE path = :path RETURNING album_id",
            )?
            .query_row(named_params! { ":path": path }, |row| row.get("album_id"))
            .optional()?;
        match album {
            Some(album_id) => {
                touched.albums.insert(album_id);
                applied.restored += 1;
            }
            None => gone.push(path.clone()),
        }
    }
    for path in &marks.missing {
        let album: Option<i64> = tx
            .prepare_cached(
                "UPDATE tracks SET missing_ns = :missing_ns WHERE path = :path RETURNING album_id",
            )?
            .query_row(
                named_params! { ":path": path, ":missing_ns": missing_ns },
                |row| row.get("album_id"),
            )
            .optional()?;
        if let Some(album_id) = album {
            touched.albums.insert(album_id);
            applied.missing += 1;
        }
    }
    Ok(gone)
}

/// A stored track under the scan's root.
struct StoredTrack {
    mtime_ns: i64,
    size: i64,
    dated: bool,
    missing_ns: Option<i64>,
    /// Read by an older [`READER_VERSION`].
    stale: bool,
}

/// The stored tracks under `root`. A rescan of one directory (the watcher's
/// common case) reads only its rows, through the index on `path`.
fn existing_tracks(conn: &Connection, root: &Path) -> Result<HashMap<String, StoredTrack>> {
    let (from, to) = match root.to_str().map(path_prefix_range) {
        Some(range) => range,
        // No stored path is under a non-UTF-8 root; read them all and let the
        // filter below decide.
        None => (String::new(), String::from(char::MAX)),
    };
    let mut stmt = conn.prepare(
        "SELECT path, mtime_ns, size, added_ns IS NOT NULL AS dated, missing_ns,
                reader_version < :reader_version AS stale
         FROM tracks WHERE path >= :from AND path < :to",
    )?;
    let params = named_params! { ":from": from, ":to": to, ":reader_version": READER_VERSION };
    let rows = stmt.query_map(params, |row| {
        Ok((
            row.get::<_, String>("path")?,
            StoredTrack {
                mtime_ns: row.get("mtime_ns")?,
                size: row.get("size")?,
                dated: row.get("dated")?,
                missing_ns: row.get("missing_ns")?,
                stale: row.get("stale")?,
            },
        ))
    })?;
    let mut out = HashMap::new();
    for row in rows {
        let (path, stamp) = row?;
        if Path::new(&path).starts_with(root) {
            out.insert(path, stamp);
        }
    }
    Ok(out)
}

/// The range of strings that start with `root` followed by a separator.
/// SQLite compares text bytewise, and the separator is ASCII, so the bound
/// is the same prefix with the separator's next byte.
fn path_prefix_range(root: &str) -> (String, String) {
    let sep = std::path::MAIN_SEPARATOR;
    let base = root.strip_suffix(sep).unwrap_or(root);
    // MAIN_SEPARATOR is '/' or '\\', so the next char is ASCII too.
    let next = char::from(sep as u8 + 1);
    (format!("{base}{sep}"), format!("{base}{next}"))
}

#[cfg(test)]
#[path = "../tests/scan/mod_test.rs"]
mod tests;
