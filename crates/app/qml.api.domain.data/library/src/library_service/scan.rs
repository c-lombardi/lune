use std::path::PathBuf;

use lune_core::ScanMode;

/// A directory to scan, inside the library folder `folder`.
#[derive(Debug, Clone)]
pub(crate) struct Scan {
    pub(crate) dir: PathBuf,
    pub(crate) folder: PathBuf,
    pub(crate) mode: ScanMode,
    /// Asked for only by the watchers, so a change it finds is sent
    /// `publish_delay` later, with the next ones.
    pub(crate) watched: bool,
}
