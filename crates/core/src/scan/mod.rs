//! Scanning a library folder: [`walk`](mod@walk) lists it, the stored
//! tracks are compared with what it found, [`checkpoint`] keeps the
//! directory mtimes that let a quick scan skip unchanged directories, and
//! [`write`](mod@write) reads the tags of new and changed files and saves
//! them.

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
    let started = Instant::now();
    let now = SystemTime::now();
    let root = resolve_root(root)?;
    let mut report = ScanReport {
        root: root.clone(),
        ..ScanReport::default()
    };

    let known = existing_tracks(conn, &root)?;
    let stored_dirs = checkpoint::stored_dirs(conn, &root, &known)?;
    let walked = walk(&root, &stored_dirs, mode, now, &mut report, progress, stop);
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
    let changes = compare(files, known, &unreadable, &skipped, &mut report);
    let mut checkpoints = Checkpoints::new(&changes.to_read);

    let tx = conn.transaction()?;
    let mut touched = Touched::default();
    mark_tracks(&tx, &changes, now, &mut touched, &mut report)?;
    checkpoints.save_listed(&tx, &stored_dirs, &skipped, listed)?;
    report.dirs_skipped = skipped;
    refresh_albums(&tx, &touched)?;
    tx.commit()?;

    read_and_write(
        conn,
        changes.to_read,
        &reader,
        &mut checkpoints,
        &mut report,
        progress,
        stop,
    )?;

    report.total_time = started.elapsed();
    report.log("scan finished");
    Ok(report)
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
    /// Unchanged tracks stored without a date added, with the date to give them.
    undated: Vec<(String, i64)>,
    /// Missing tracks found again, unchanged.
    restored: Vec<String>,
    /// Tracks no longer on disk.
    missing: Vec<String>,
}

fn compare(
    files: Vec<FoundFile>,
    mut known: HashMap<String, Stored>,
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
                    changes.restored.push(file.path.clone());
                } else {
                    report.unchanged += 1;
                }
                if !stored.dated {
                    changes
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
            changes.missing.push(path);
        }
    }
    report.files_found = found;
    changes
}

/// Dates the undated tracks and marks the restored and missing ones.
fn mark_tracks(
    tx: &Transaction<'_>,
    changes: &Changes,
    now: SystemTime,
    touched: &mut Touched,
    report: &mut ScanReport,
) -> Result<()> {
    for (path, added_ns) in &changes.undated {
        report.dated += tx
            .prepare_cached(
                "UPDATE tracks SET added_ns = :added_ns WHERE path = :path AND added_ns IS NULL",
            )?
            .execute(named_params! { ":path": path, ":added_ns": added_ns })?;
    }
    for path in &changes.restored {
        let album: Option<i64> = tx
            .prepare_cached(
                "UPDATE tracks SET missing_ns = NULL WHERE path = :path RETURNING album_id",
            )?
            .query_row(named_params! { ":path": path }, |row| row.get("album_id"))
            .optional()?;
        if let Some(album_id) = album {
            touched.albums.insert(album_id);
            report.restored += 1;
        }
    }
    for path in &changes.missing {
        let album: Option<i64> = tx
            .prepare_cached(
                "UPDATE tracks SET missing_ns = :missing_ns WHERE path = :path RETURNING album_id",
            )?
            .query_row(
                named_params! { ":path": path, ":missing_ns": unix_ns(now) },
                |row| row.get("album_id"),
            )
            .optional()?;
        if let Some(album_id) = album {
            touched.albums.insert(album_id);
            report.missing += 1;
        }
    }
    Ok(())
}

/// The stored tracks under `root`. A rescan of one directory (the watcher's
/// common case) reads only its rows, through the index on `path`.
struct Stored {
    mtime_ns: i64,
    size: i64,
    dated: bool,
    missing_ns: Option<i64>,
    /// Read by an older [`READER_VERSION`].
    stale: bool,
}

fn existing_tracks(conn: &Connection, root: &Path) -> Result<HashMap<String, Stored>> {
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
            Stored {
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
