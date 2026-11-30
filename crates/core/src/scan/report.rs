//! What a scan reports: its progress, its counts, and the files it left out.

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScanMode {
    /// Skips directories whose mtime hasn't changed since the last scan: one
    /// stat per directory instead of per file. A directory's mtime changes
    /// when entries are added, removed, or renamed, but not when a file in it
    /// is rewritten in place, so such edits are missed.
    Quick,
    /// Stats every file.
    Thorough,
}

/// How far a scan has got, reported as it goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanProgress {
    /// Checking directories: how many so far, skipped by a quick scan or
    /// listed, and the audio files found in those listed. Files in skipped
    /// directories aren't counted, as they haven't changed.
    Listing { dirs: usize, files: usize },
    /// Reading the tags of new and changed files.
    Reading { done: usize, total: usize },
}

#[derive(Debug, Clone, Default)]
pub struct ScanReport {
    pub root: PathBuf,
    pub files_found: usize,
    pub added: usize,
    pub updated: usize,
    pub unchanged: usize,
    /// Tracks newly marked missing. They are kept, hidden from the library,
    /// and come back as they were if the file reappears.
    pub missing: usize,
    /// Missing tracks found again, unchanged.
    pub restored: usize,
    /// Unchanged tracks that got a date added (rows from before schema v5).
    pub dated: usize,
    /// Tracks deleted because their file turned out to hold a codec that
    /// can't be played (rows from before that was checked).
    pub removed: usize,
    /// What the scan saw but didn't add, in no particular order.
    pub left_out: Vec<LeftOut>,
    /// Directories a quick scan skipped as unchanged. None held a file whose
    /// tags failed or that couldn't be read when it was last listed, as such a
    /// directory is listed again, so only links, non-UTF-8 names, and files in
    /// a codec that can't be played can be left out unseen in one.
    pub dirs_skipped: HashSet<PathBuf>,
    /// The scan was asked to stop before it finished. A stop while listing
    /// changes nothing; one while reading tags keeps what was read, and the
    /// next scan lists the unfinished directories again.
    pub stopped: bool,
    /// Every directory reached was listed (it wasn't stopped while listing),
    /// so the links, names, and unreadable entries in `left_out`, and
    /// `dirs_skipped`, are all there. Tags failures are all there only if it
    /// wasn't stopped at all.
    pub listed: bool,
    pub walk_time: Duration,
    pub total_time: Duration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeftOut {
    pub path: PathBuf,
    pub reason: LeftOutReason,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LeftOutReason {
    /// The file was opened but its tags couldn't be read, for this reason.
    /// It is retried by every scan.
    Tags(String),
    /// An audio file that is a link, which the walk doesn't follow.
    Link,
    /// An audio file whose name isn't valid UTF-8.
    NonUtf8Name,
    /// A file, directory, or entry that couldn't be opened or read, for this
    /// reason. Tracks in or under it are kept as they are rather than marked
    /// missing, and it is retried by every scan.
    Unreadable(String),
    /// A file in a codec the engine can't decode, named as
    /// [`crate::TrackMeta::codec`] names it. A quick scan that skips its directory
    /// doesn't read it again.
    UnsupportedCodec(String),
}

/// How many of a list of [`LeftOut`] there are for each reason.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct LeftOutCounts {
    pub tags: usize,
    pub links: usize,
    pub non_utf8_names: usize,
    pub unreadable: usize,
    pub unsupported_codecs: usize,
}

impl LeftOutCounts {
    pub fn of(files: &[LeftOut]) -> Self {
        let mut counts = Self::default();
        for file in files {
            *match file.reason {
                LeftOutReason::Tags(_) => &mut counts.tags,
                LeftOutReason::Link => &mut counts.links,
                LeftOutReason::NonUtf8Name => &mut counts.non_utf8_names,
                LeftOutReason::Unreadable(_) => &mut counts.unreadable,
                LeftOutReason::UnsupportedCodec(_) => &mut counts.unsupported_codecs,
            } += 1;
        }
        counts
    }
}

impl ScanReport {
    pub(super) fn count(&mut self, applied: super::ScanApplied) {
        self.added += applied.added;
        self.updated += applied.updated;
        self.dated += applied.dated;
        self.restored += applied.restored;
        self.missing += applied.missing;
        self.removed += applied.removed;
    }

    pub(super) fn left_out(&mut self, path: PathBuf, reason: LeftOutReason) {
        self.left_out.push(LeftOut { path, reason });
    }

    /// Logs the counts: the lists can be long, and each entry was logged as
    /// it was found.
    pub(super) fn log(&self, message: &str) {
        tracing::info!(
            root = %self.root.display(),
            found = self.files_found,
            added = self.added,
            updated = self.updated,
            unchanged = self.unchanged,
            missing = self.missing,
            restored = self.restored,
            dated = self.dated,
            removed = self.removed,
            left_out = self.left_out.len(),
            dirs_skipped = self.dirs_skipped.len(),
            stopped = self.stopped,
            listed = self.listed,
            walk_time = ?self.walk_time,
            total_time = ?self.total_time,
            "{message}"
        );
    }
}
