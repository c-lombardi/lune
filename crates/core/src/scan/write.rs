//! Saving tracks: the scan's tag-reading pipeline, and the track and album
//! writes it shares with pruning and synthetic libraries.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::mpsc::sync_channel;

use rusqlite::{OptionalExtension, Transaction, named_params};

use super::checkpoint::Checkpoints;
use super::report::{LeftOutReason, ScanProgress, ScanReport};
use super::{ScanApplied, ScanWrite, Write};
use crate::error::guarded;
use crate::normalize;
use crate::query::ALBUM_TRACK_ORDER;
use crate::tags::{PLAYABLE_CODECS, READER_VERSION, TrackMeta};
use crate::{CoreError, Result};

pub(super) const BATCH_SIZE: usize = 500;

/// Rows a scan changed, for [`refresh_albums`] to bring up to date.
#[derive(Default)]
pub(crate) struct Touched {
    pub(crate) albums: HashSet<i64>,
    /// Covers that may have lost their last track.
    pub(crate) art: HashSet<i64>,
}

/// A file on disk, as [`upsert_track`] saves it.
pub(crate) struct FoundFile {
    pub(crate) path: String,
    pub(crate) mtime_ns: i64,
    pub(crate) size: i64,
    pub(crate) added_ns: Option<i64>,
    /// Whether the DB already has a row for this path.
    pub(crate) known: bool,
}

/// Reads the tags of `files` and hands them to `write` in batches.
pub(super) fn read_and_write(
    files: Vec<FoundFile>,
    reader: &(impl Fn(&Path) -> Result<TrackMeta> + Sync),
    checkpoints: &mut Checkpoints,
    report: &mut ScanReport,
    progress: &mut dyn FnMut(ScanProgress),
    stop: &dyn Fn() -> bool,
    write: &mut dyn FnMut(ScanWrite) -> Result<ScanApplied>,
) -> Result<()> {
    let total = files.len();
    if total == 0 {
        return Ok(());
    }
    progress(ScanProgress::Reading { done: 0, total });
    std::thread::scope(|scope| {
        let (sender, receiver) = sync_channel(BATCH_SIZE * 2);
        // One file at a time, so a network share or spinning disk sees one
        // request in flight. Reading runs on its own thread so DB writes
        // overlap it.
        scope.spawn(move || {
            for file in files {
                let path = Path::new(&file.path);
                let meta = guarded(path, CoreError::TagPanic, || reader(path));
                // A send error means the writer stopped (DB error); stop reading too.
                if sender.send((file, meta)).is_err() {
                    break;
                }
            }
        });

        let mut batch = Batch::default();
        for (done, (file, meta)) in receiver.into_iter().enumerate() {
            batch.add(file, meta, checkpoints, report);
            progress(ScanProgress::Reading {
                done: done + 1,
                total,
            });
            if batch.files >= BATCH_SIZE {
                batch.send(write, report)?;
            }
            // Dropping the receiver stops the reader. What it read is saved.
            if stop() {
                report.stopped = true;
                break;
            }
        }
        batch.send(write, report)
    })
}

/// Files read since the last write, with the directories they finished, so
/// stopping after any batch leaves the DB consistent.
#[derive(Default)]
struct Batch {
    files: usize,
    tracks: Vec<(FoundFile, TrackMeta)>,
    unplayable: Vec<String>,
    dirs: Vec<(String, i64)>,
}

impl Batch {
    fn add(
        &mut self,
        file: FoundFile,
        meta: Result<TrackMeta>,
        checkpoints: &mut Checkpoints,
        report: &mut ScanReport,
    ) {
        self.files += 1;
        let path = file.path.clone();
        match meta {
            Ok(meta) if !PLAYABLE_CODECS.contains(&meta.codec.as_str()) => {
                tracing::info!(path, codec = meta.codec, "skipping unplayable file");
                if file.known {
                    self.unplayable.push(file.path);
                }
                // Its directory isn't marked failed, unlike for a tags
                // failure: reading it again can't help until it changes.
                report.left_out(
                    PathBuf::from(&path),
                    LeftOutReason::UnsupportedCodec(meta.codec),
                );
            }
            Ok(meta) => self.tracks.push((file, meta)),
            Err(err) => {
                tracing::warn!(%err, "skipping unreadable file");
                checkpoints.fail(&path);
                let cause = err.file_cause();
                let reason = match err {
                    CoreError::Io { .. } => LeftOutReason::Unreadable(cause),
                    _ => LeftOutReason::Tags(cause),
                };
                report.left_out(PathBuf::from(&path), reason);
            }
        }
        self.dirs.extend(checkpoints.read(&path));
    }

    fn send(
        &mut self,
        write: &mut dyn FnMut(ScanWrite) -> Result<ScanApplied>,
        report: &mut ScanReport,
    ) -> Result<()> {
        if self.files == 0 {
            return Ok(());
        }
        let Self {
            tracks,
            unplayable,
            dirs,
            ..
        } = std::mem::take(self);
        report.count(write(ScanWrite(Write::Read {
            tracks,
            unplayable,
            dirs,
        }))?);
        Ok(())
    }
}

/// Saves the tracks read and deletes the known ones found unplayable.
pub(super) fn save_read(
    tx: &Transaction<'_>,
    tracks: &[(FoundFile, TrackMeta)],
    unplayable: &[String],
    touched: &mut Touched,
    applied: &mut ScanApplied,
) -> Result<()> {
    for path in unplayable {
        if delete_track(tx, path, touched)? {
            applied.removed += 1;
        }
    }
    for (file, meta) in tracks {
        upsert_track(tx, file, meta, touched)?;
        if file.known {
            applied.updated += 1;
        } else {
            applied.added += 1;
        }
    }
    Ok(())
}

/// Returns whether there was a track at `path`.
fn delete_track(tx: &Transaction<'_>, path: &str, touched: &mut Touched) -> Result<bool> {
    let deleted = tx
        .prepare_cached("DELETE FROM tracks WHERE path = :path RETURNING album_id, art_id")?
        .query_row(named_params! { ":path": path }, |row| {
            Ok((row.get("album_id")?, row.get::<_, Option<i64>>("art_id")?))
        })
        .optional()?;
    if let Some((album_id, art_id)) = deleted {
        touched.albums.insert(album_id);
        touched.art.extend(art_id);
    }
    Ok(deleted.is_some())
}

pub(crate) fn upsert_track(
    tx: &Transaction<'_>,
    file: &FoundFile,
    meta: &TrackMeta,
    touched: &mut Touched,
) -> Result<()> {
    let album_artist = meta
        .album_artist
        .as_deref()
        .or(meta.artist.as_deref())
        .unwrap_or("");
    let album_title = meta.album.as_deref().unwrap_or("");
    // The no-op DO UPDATE makes RETURNING yield the existing row's id.
    // Display strings are refreshed afterwards in `refresh_albums`.
    let album_id: i64 = tx
        .prepare_cached(
            "INSERT INTO albums (album_artist, album_artist_key, title, title_key)
             VALUES (:album_artist, :album_artist_key, :title, :title_key)
             ON CONFLICT (album_artist_key, title_key) DO UPDATE SET id = id
             RETURNING id",
        )?
        .query_row(
            named_params! {
                ":album_artist": album_artist,
                ":album_artist_key": normalize::key(album_artist),
                ":title": album_title,
                ":title_key": normalize::key(album_title),
            },
            |row| row.get("id"),
        )?;

    let art_id: Option<i64> = match &meta.art {
        Some(art) => Some(
            tx.prepare_cached(
                "INSERT INTO art (hash, mime) VALUES (:hash, :mime)
                 ON CONFLICT (hash) DO UPDATE SET id = id
                 RETURNING id",
            )?
            .query_row(
                named_params! { ":hash": art.hash, ":mime": art.mime },
                |row| row.get("id"),
            )?,
        ),
        None => None,
    };

    if file.known {
        let old: Option<(i64, Option<i64>)> = tx
            .prepare_cached("SELECT album_id, art_id FROM tracks WHERE path = :path")?
            .query_row(named_params! { ":path": file.path }, |row| {
                Ok((row.get("album_id")?, row.get("art_id")?))
            })
            .optional()?;
        if let Some((old_album, old_art)) = old {
            touched.albums.insert(old_album);
            touched.art.extend(old_art);
        }
    }
    touched.albums.insert(album_id);

    // Upsert keeps the track id stable across rescans (the queue refers to it).
    let track_id: i64 = tx
        .prepare_cached(
            "INSERT INTO tracks (path, mtime_ns, size, title, artist, album_artist, album_id,
                             disc_no, track_no, year, duration_ms, codec, sample_rate, art_id,
                             album, added_ns, bitrate_kbps, reader_version, genre,
                             rg_track_gain, rg_track_peak, rg_album_gain, rg_album_peak)
         VALUES (:path, :mtime_ns, :size, :title, :artist, :album_artist, :album_id,
                 :disc_no, :track_no, :year, :duration_ms, :codec, :sample_rate, :art_id,
                 :album, :added_ns, :bitrate_kbps, :reader_version, :genre,
                 :rg_track_gain, :rg_track_peak, :rg_album_gain, :rg_album_peak)
         ON CONFLICT (path) DO UPDATE SET
             mtime_ns = excluded.mtime_ns, size = excluded.size, title = excluded.title,
             artist = excluded.artist, album_artist = excluded.album_artist,
             album_id = excluded.album_id, disc_no = excluded.disc_no,
             track_no = excluded.track_no, year = excluded.year,
             duration_ms = excluded.duration_ms, codec = excluded.codec,
             sample_rate = excluded.sample_rate, art_id = excluded.art_id,
             album = excluded.album, bitrate_kbps = excluded.bitrate_kbps,
             reader_version = excluded.reader_version, genre = excluded.genre,
             rg_track_gain = excluded.rg_track_gain, rg_track_peak = excluded.rg_track_peak,
             rg_album_gain = excluded.rg_album_gain, rg_album_peak = excluded.rg_album_peak,
             added_ns = COALESCE(tracks.added_ns, excluded.added_ns),
             missing_ns = NULL
         RETURNING id",
        )?
        .query_row(
            named_params! {
                ":path": file.path,
                ":mtime_ns": file.mtime_ns,
                ":size": file.size,
                ":title": meta.title,
                ":artist": meta.artist,
                ":album_artist": meta.album_artist,
                ":album_id": album_id,
                ":disc_no": meta.disc_no,
                ":track_no": meta.track_no,
                ":year": meta.year,
                ":duration_ms": i64::try_from(meta.duration_ms).unwrap_or(i64::MAX),
                ":codec": meta.codec,
                ":sample_rate": meta.sample_rate,
                ":art_id": art_id,
                ":album": meta.album,
                ":added_ns": file.added_ns,
                ":bitrate_kbps": meta.bitrate_kbps,
                ":reader_version": READER_VERSION,
                ":genre": meta.genre,
                ":rg_track_gain": meta.replaygain.track_gain,
                ":rg_track_peak": meta.replaygain.track_peak,
                ":rg_album_gain": meta.replaygain.album_gain,
                ":rg_album_peak": meta.replaygain.album_peak,
            },
            |row| row.get("id"),
        )?;
    tx.prepare_cached(
        "INSERT INTO track_tags (track_id, json) VALUES (:track_id, :json)
         ON CONFLICT (track_id) DO UPDATE SET json = excluded.json",
    )?
    .execute(named_params! {
        ":track_id": track_id,
        ":json": serde_json::to_string(&meta.details)?,
    })?;
    Ok(())
}

/// Display strings come from the album's first track in album order (the
/// same fallback as identity: album artist, else track artist), so a tag fix
/// such as a capitalization change shows up on rescan.
pub(crate) fn refresh_albums(tx: &Transaction<'_>, touched: &Touched) -> Result<()> {
    let mut delete_art = tx.prepare_cached(
        "DELETE FROM art WHERE id = :id AND NOT EXISTS (SELECT 1 FROM tracks WHERE art_id = :id)",
    )?;
    for id in &touched.art {
        delete_art.execute(named_params! { ":id": id })?;
    }
    if touched.albums.is_empty() {
        return Ok(());
    }
    let first_track = |column: &str| {
        format!(
            "(SELECT {column} FROM tracks t WHERE t.album_id = albums.id AND t.missing_ns IS NULL
              ORDER BY {ALBUM_TRACK_ORDER} LIMIT 1)"
        )
    };
    let mut update = tx.prepare_cached(&format!(
        "UPDATE albums SET
             year_max = (SELECT MAX(year) FROM tracks
                         WHERE album_id = albums.id AND missing_ns IS NULL),
             art_id = (SELECT t.art_id FROM tracks t
                       WHERE t.album_id = albums.id AND t.art_id IS NOT NULL
                         AND t.missing_ns IS NULL
                       ORDER BY {ALBUM_TRACK_ORDER}
                       LIMIT 1),
             genre = (SELECT t.genre FROM tracks t
                      WHERE t.album_id = albums.id AND t.genre IS NOT NULL
                        AND t.missing_ns IS NULL
                      ORDER BY {ALBUM_TRACK_ORDER}
                      LIMIT 1)
         WHERE id = :id"
    ))?;
    // Only rewrites when the strings differ, so `execute` returns 1 exactly
    // when the display changed. Rows from schema v1 have no album tag (NULL)
    // and keep the current title.
    let new_artist = first_track("COALESCE(t.album_artist, t.artist, '')");
    let new_title = first_track("t.album");
    let mut update_display = tx.prepare_cached(&format!(
        "UPDATE albums SET
             album_artist = COALESCE({new_artist}, album_artist),
             title = COALESCE({new_title}, title)
         WHERE id = :id
           AND (album_artist IS NOT COALESCE({new_artist}, album_artist)
                OR title IS NOT COALESCE({new_title}, title))"
    ))?;
    // The FTS rows copy the album strings; the tracks' update trigger rebuilds them.
    let mut reindex =
        tx.prepare_cached("UPDATE tracks SET album_id = album_id WHERE album_id = :id")?;
    let mut delete_empty = tx.prepare_cached(
        "DELETE FROM albums
         WHERE id = :id AND NOT EXISTS (SELECT 1 FROM tracks WHERE album_id = :id)",
    )?;
    for id in &touched.albums {
        let id = named_params! { ":id": id };
        update.execute(id)?;
        if update_display.execute(id)? > 0 {
            reindex.execute(id)?;
        }
        delete_empty.execute(id)?;
    }
    Ok(())
}
