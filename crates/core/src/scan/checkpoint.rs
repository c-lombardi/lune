//! The stored directory mtimes a quick scan compares with the disk to skip
//! unchanged directories. A directory's mtime is only stored once all its
//! files are saved, so a scan that stops early lists the rest again.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use rusqlite::{Connection, Transaction, named_params};

use super::write::FoundFile;
use super::{Stored, path_prefix_range};
use crate::Result;

/// The stored directory mtimes for `root` and everything under it. The
/// directories of tracks in `known` read by an older reader come back as 0,
/// so a quick scan lists them and the tracks are read again.
pub(super) fn stored_dirs(
    conn: &Connection,
    root: &Path,
    known: &HashMap<String, Stored>,
) -> Result<HashMap<String, i64>> {
    let Some(root) = root.to_str() else {
        return Ok(HashMap::new());
    };
    let (from, to) = path_prefix_range(root);
    let mut stmt = conn.prepare(
        "SELECT path, mtime_ns FROM dirs
         WHERE path = :root OR (path >= :from AND path < :to)",
    )?;
    let rows = stmt.query_map(
        named_params! { ":root": root, ":from": from, ":to": to },
        |row| Ok((row.get("path")?, row.get("mtime_ns")?)),
    )?;
    let mut dirs: HashMap<String, i64> = rows.collect::<rusqlite::Result<_>>()?;
    for (path, stored) in known {
        if stored.stale
            && stored.missing_ns.is_none()
            && let Some(mtime) = parent_str(path).and_then(|dir| dirs.get_mut(dir))
        {
            *mtime = 0;
        }
    }
    Ok(dirs)
}

fn save_dir(tx: &Transaction<'_>, dir: &str, mtime_ns: i64) -> Result<()> {
    tx.prepare_cached("INSERT OR REPLACE INTO dirs (path, mtime_ns) VALUES (:path, :mtime_ns)")?
        .execute(named_params! { ":path": dir, ":mtime_ns": mtime_ns })?;
    Ok(())
}

fn parent_str(path: &str) -> Option<&str> {
    Path::new(path).parent().and_then(Path::to_str)
}

/// Listed directories still waiting for some of their files to be read.
#[derive(Default)]
pub(super) struct Checkpoints {
    /// Files left to read in each directory.
    pending: HashMap<String, usize>,
    /// The mtime to store for each, once its files are saved.
    listed: HashMap<String, i64>,
    /// Directories with a file whose tags failed: not skipped next time, so
    /// the file is retried.
    failed: HashSet<String>,
}

impl Checkpoints {
    /// Directories wait for their files in `to_read` to be read before they
    /// are saved.
    pub(super) fn new(to_read: &[FoundFile]) -> Self {
        let mut checkpoints = Self::default();
        for file in to_read {
            if let Some(dir) = parent_str(&file.path) {
                *checkpoints.pending.entry(dir.to_owned()).or_default() += 1;
            }
        }
        checkpoints
    }

    /// Replaces the stored rows of the directories under the walked root
    /// (`stored`) with the ones the walk `listed`, keeping the `skipped` ones.
    pub(super) fn save_listed(
        &mut self,
        tx: &Transaction<'_>,
        stored: &HashMap<String, i64>,
        skipped: &HashSet<PathBuf>,
        listed: Vec<(String, i64)>,
    ) -> Result<()> {
        // Forgetting a directory only costs listing it again, so stale rows go
        // now; the listed ones come back as they are finished.
        let mut forget = tx.prepare_cached("DELETE FROM dirs WHERE path = :path")?;
        for dir in stored.keys() {
            if !skipped.contains(Path::new(dir)) {
                forget.execute(named_params! { ":path": dir })?;
            }
        }
        // Every directory reached gets a row now, as a quick scan finds the
        // subdirectories of a skipped one by their rows. Unfinished ones are
        // stored as 0 (list again) until their files are saved.
        for (dir, mtime) in listed {
            if self.pending.contains_key(&dir) {
                save_dir(tx, &dir, 0)?;
                self.listed.insert(dir, mtime);
            } else {
                save_dir(tx, &dir, mtime)?;
            }
        }
        Ok(())
    }

    /// Keeps the directory of `path`, whose tags failed, from being skipped
    /// by the next quick scan.
    pub(super) fn fail(&mut self, path: &str) {
        self.failed.extend(parent_str(path).map(str::to_owned));
    }

    /// Counts `path` as saved, and saves its directory's mtime if that was
    /// the directory's last file.
    pub(super) fn read(&mut self, tx: &Transaction<'_>, path: &str) -> Result<()> {
        let Some(dir) = parent_str(path) else {
            return Ok(());
        };
        let Some(left) = self.pending.get_mut(dir) else {
            return Ok(());
        };
        *left -= 1;
        if *left > 0 {
            return Ok(());
        }
        self.pending.remove(dir);
        let Some(mtime) = self.listed.remove(dir) else {
            return Ok(());
        };
        let mtime = if self.failed.remove(dir) { 0 } else { mtime };
        save_dir(tx, dir, mtime)
    }
}
