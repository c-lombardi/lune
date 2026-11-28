//! Library folder bookkeeping outside a scan: removing the tracks of
//! folders taken out of the library, forgetting missing tracks, and when
//! each folder was last scanned.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use rusqlite::{Connection, OptionalExtension, named_params};

use super::write::{Touched, refresh_albums};
use crate::Result;
use crate::db::unix_ns;

/// Removes the tracks that are under none of `folders`. Returns how many,
/// or `None` if any folder can't be resolved (e.g. an unmounted drive): its
/// tracks can't be told apart then, so nothing is removed.
pub(crate) fn prune(conn: &mut Connection, folders: &[PathBuf]) -> Result<Option<usize>> {
    // Keyed by the path as configured, so unlike tracks these can be told
    // apart even while a folder is unavailable.
    forget_folder_scans(conn, folders)?;
    // Tracks are stored under the canonical root the scan walked.
    let mut roots = Vec::with_capacity(folders.len() * 2);
    for folder in folders {
        match std::fs::canonicalize(folder) {
            Ok(canonical) => roots.push(canonical),
            Err(err) => {
                tracing::warn!(%err, folder = %folder.display(), "folder unavailable; nothing pruned");
                return Ok(None);
            }
        }
        roots.push(folder.clone());
    }
    let inside = |path: &str| roots.iter().any(|root| Path::new(path).starts_with(root));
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
    refresh_albums(&tx, &touched)?;
    tx.commit()?;
    if !outside.is_empty() {
        tracing::info!(
            removed = outside.len(),
            "pruned tracks outside the library folders"
        );
    }
    Ok(Some(outside.len()))
}

pub(crate) fn record_folder_scan(conn: &Connection, folder: &Path, at: SystemTime) -> Result<()> {
    let Some(folder) = folder.to_str() else {
        return Ok(());
    };
    conn.prepare_cached(
        "INSERT OR REPLACE INTO folder_scans (path, scanned_ns) VALUES (:path, :scanned_ns)",
    )?
    .execute(named_params! { ":path": folder, ":scanned_ns": unix_ns(at) })?;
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

pub(crate) fn folder_scans(conn: &Connection, folders: &[PathBuf]) -> Result<Vec<Option<i64>>> {
    let mut stmt = conn.prepare_cached("SELECT scanned_ns FROM folder_scans WHERE path = :path")?;
    let mut scans = Vec::with_capacity(folders.len());
    for folder in folders {
        scans.push(match folder.to_str() {
            Some(path) => stmt
                .query_row(named_params! { ":path": path }, |row| row.get("scanned_ns"))
                .optional()?,
            None => None,
        });
    }
    Ok(scans)
}

/// Deletes the missing tracks in `ids`, or every missing track for `None`.
/// Tracks that are present are never deleted. Returns how many were.
pub(crate) fn forget_missing(conn: &mut Connection, ids: Option<&[i64]>) -> Result<usize> {
    let tx = conn.transaction()?;
    let mut deleted: Vec<(i64, Option<i64>)> = Vec::new();
    {
        let columns = |row: &rusqlite::Row<'_>| Ok((row.get("album_id")?, row.get("art_id")?));
        match ids {
            None => {
                let mut stmt = tx.prepare(
                    "DELETE FROM tracks WHERE missing_ns IS NOT NULL RETURNING album_id, art_id",
                )?;
                for row in stmt.query_map([], columns)? {
                    deleted.push(row?);
                }
            }
            Some(ids) => {
                let mut stmt = tx.prepare(
                    "DELETE FROM tracks WHERE id = :id AND missing_ns IS NOT NULL
                     RETURNING album_id, art_id",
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
    for (album_id, art_id) in &deleted {
        touched.albums.insert(*album_id);
        touched.art.extend(*art_id);
    }
    refresh_albums(&tx, &touched)?;
    tx.commit()?;
    Ok(deleted.len())
}

#[cfg(test)]
#[path = "../tests/scan/prune_test.rs"]
mod tests;
