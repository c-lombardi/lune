//! Library folder bookkeeping outside a scan: removing the tracks of
//! folders taken out of the library, forgetting missing tracks, and when
//! each folder was last scanned.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use rusqlite::{Connection, OptionalExtension, named_params};

use super::report::ScanMode;
use super::write::{Touched, refresh_albums};
use crate::Result;
use crate::db::unix_ns;
use crate::lists;

/// When a library folder was last scanned, in Unix nanoseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FolderScan {
    pub scanned_ns: i64,
    /// `None` if it never had a thorough scan.
    pub thorough_ns: Option<i64>,
}

/// Removes the tracks that are under none of `folders`, and takes them out
/// of the playlists. Returns their ids, or `None` if any folder can't be
/// resolved (e.g. an unmounted drive): its tracks can't be told apart then,
/// so nothing is removed.
pub(crate) fn prune(conn: &mut Connection, folders: &[PathBuf]) -> Result<Option<Vec<i64>>> {
    // Keyed by the path as configured, so unlike tracks these can be told
    // apart even while a folder is unavailable.
    forget_folder_scans(conn, folders)?;
    let Some(roots) = roots(folders) else {
        return Ok(None);
    };
    let inside = |path: &str| inside(Path::new(path), &roots);
    let tx = conn.transaction()?;
    let outside: Vec<(i64, i64, Option<i64>)> = {
        let mut stmt = tx.prepare("SELECT id, album_id, art_id, path FROM tracks")?;
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, i64>("id")?,
                row.get::<_, i64>("album_id")?,
                row.get::<_, Option<i64>>("art_id")?,
                row.get::<_, String>("path")?,
            ))
        })?;
        let mut outside = Vec::new();
        for row in rows {
            let (id, album_id, art_id, path) = row?;
            if !inside(&path) {
                outside.push((id, album_id, art_id));
            }
        }
        outside
    };
    let mut touched = Touched::default();
    {
        let mut delete = tx.prepare_cached("DELETE FROM tracks WHERE id = :id")?;
        for (id, album_id, art_id) in &outside {
            delete.execute(named_params! { ":id": id })?;
            touched.albums.insert(*album_id);
            touched.art.extend(*art_id);
        }
    }
    {
        let mut stmt = tx.prepare("SELECT path FROM dirs")?;
        let dirs: Vec<String> = stmt
            .query_map([], |row| row.get("path"))?
            .collect::<rusqlite::Result<_>>()?;
        let mut delete = tx.prepare_cached("DELETE FROM dirs WHERE path = :path")?;
        for dir in dirs.iter().filter(|dir| !inside(dir)) {
            delete.execute(named_params! { ":path": dir })?;
        }
    }
    let removed: Vec<i64> = outside.iter().map(|&(id, _, _)| id).collect();
    lists::forget_tracks(&tx, &removed)?;
    refresh_albums(&tx, &touched)?;
    tx.commit()?;
    if !removed.is_empty() {
        tracing::info!(
            removed = removed.len(),
            "pruned tracks outside the library folders"
        );
    }
    Ok(Some(removed))
}

/// The ids among `tracks` (each id and path) that [`prune`] to `folders`
/// would remove, or `None` when it would remove nothing because a folder
/// can't be resolved.
pub fn tracks_outside<'a>(
    tracks: impl IntoIterator<Item = (i64, &'a Path)>,
    folders: &[PathBuf],
) -> Option<Vec<i64>> {
    let roots = roots(folders)?;
    Some(
        tracks
            .into_iter()
            .filter(|(_, path)| !inside(path, &roots))
            .map(|(id, _)| id)
            .collect(),
    )
}

/// Each folder as configured and with links resolved: tracks are stored
/// under the resolved root the scan walked. `None` if any can't be resolved.
fn roots(folders: &[PathBuf]) -> Option<Vec<PathBuf>> {
    let mut roots = Vec::with_capacity(folders.len() * 2);
    for folder in folders {
        match resolved_roots(folder) {
            Ok(both) => roots.extend(both),
            Err(err) => {
                tracing::warn!(%err, folder = %folder.display(), "folder unavailable; nothing pruned");
                return None;
            }
        }
    }
    Some(roots)
}

/// Each folder as configured, and with links resolved where it can be: the
/// roots a scan of the folders writes under.
pub fn folder_roots(folders: &[PathBuf]) -> Vec<PathBuf> {
    folders
        .iter()
        .flat_map(|folder| {
            resolved_roots(folder)
                .map(Vec::from)
                .unwrap_or_else(|_| vec![folder.clone()])
        })
        .collect()
}

fn resolved_roots(folder: &Path) -> std::io::Result<[PathBuf; 2]> {
    Ok([folder.to_path_buf(), std::fs::canonicalize(folder)?])
}

pub(super) fn inside(path: &Path, roots: &[PathBuf]) -> bool {
    roots.iter().any(|root| path.starts_with(root))
}

pub(crate) fn record_folder_scan(
    conn: &Connection,
    folder: &Path,
    at: SystemTime,
    mode: ScanMode,
) -> Result<()> {
    let Some(folder) = folder.to_str() else {
        return Ok(());
    };
    let at = unix_ns(at);
    let thorough = (mode == ScanMode::Thorough).then_some(at);
    conn.prepare_cached(
        "INSERT INTO folder_scans (path, scanned_ns, thorough_ns)
         VALUES (:path, :scanned_ns, :thorough_ns)
         ON CONFLICT (path) DO UPDATE SET
             scanned_ns = excluded.scanned_ns,
             thorough_ns = COALESCE(excluded.thorough_ns, thorough_ns)",
    )?
    .execute(named_params! { ":path": folder, ":scanned_ns": at, ":thorough_ns": thorough })?;
    Ok(())
}

/// Deletes the scan times of folders not in `folders`.
fn forget_folder_scans(conn: &Connection, folders: &[PathBuf]) -> Result<()> {
    let keep: HashSet<&str> = folders.iter().filter_map(|f| f.to_str()).collect();
    let mut stmt = conn.prepare("SELECT path FROM folder_scans")?;
    let recorded: Vec<String> = stmt
        .query_map([], |row| row.get("path"))?
        .collect::<rusqlite::Result<_>>()?;
    let mut delete = conn.prepare_cached("DELETE FROM folder_scans WHERE path = :path")?;
    for folder in recorded.iter().filter(|f| !keep.contains(f.as_str())) {
        delete.execute(named_params! { ":path": folder })?;
    }
    Ok(())
}

pub(crate) fn folder_scans(
    conn: &Connection,
    folders: &[PathBuf],
) -> Result<Vec<Option<FolderScan>>> {
    let mut stmt =
        conn.prepare_cached("SELECT scanned_ns, thorough_ns FROM folder_scans WHERE path = :path")?;
    let mut scans = Vec::with_capacity(folders.len());
    for folder in folders {
        scans.push(match folder.to_str() {
            Some(path) => stmt
                .query_row(named_params! { ":path": path }, |row| {
                    Ok(FolderScan {
                        scanned_ns: row.get("scanned_ns")?,
                        thorough_ns: row.get("thorough_ns")?,
                    })
                })
                .optional()?,
            None => None,
        });
    }
    Ok(scans)
}

/// Deletes the missing tracks in `ids`, or every missing track for `None`,
/// and takes them out of the playlists. Tracks that are present are never
/// deleted. Returns the ids of those that were.
pub(crate) fn forget_missing(conn: &mut Connection, ids: Option<&[i64]>) -> Result<Vec<i64>> {
    let tx = conn.transaction()?;
    let mut deleted: Vec<(i64, i64, Option<i64>)> = Vec::new();
    {
        let columns = |row: &rusqlite::Row<'_>| {
            Ok((row.get("id")?, row.get("album_id")?, row.get("art_id")?))
        };
        match ids {
            None => {
                let mut stmt = tx.prepare(
                    "DELETE FROM tracks WHERE missing_ns IS NOT NULL
                     RETURNING id, album_id, art_id",
                )?;
                for row in stmt.query_map([], columns)? {
                    deleted.push(row?);
                }
            }
            Some(ids) => {
                let mut stmt = tx.prepare(
                    "DELETE FROM tracks WHERE id = :id AND missing_ns IS NOT NULL
                     RETURNING id, album_id, art_id",
                )?;
                for id in ids {
                    deleted.extend(
                        stmt.query_row(named_params! { ":id": id }, columns)
                            .optional()?,
                    );
                }
            }
        }
    }
    let mut touched = Touched::default();
    for (_, album_id, art_id) in &deleted {
        touched.albums.insert(*album_id);
        touched.art.extend(*art_id);
    }
    let deleted: Vec<i64> = deleted.into_iter().map(|(id, _, _)| id).collect();
    lists::forget_tracks(&tx, &deleted)?;
    refresh_albums(&tx, &touched)?;
    tx.commit()?;
    Ok(deleted)
}

#[cfg(test)]
#[path = "../tests/scan/prune_test.rs"]
mod tests;
