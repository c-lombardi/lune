use std::path::PathBuf;

use lune_core::FolderScan;

pub struct Folder {
    pub path: PathBuf,
    /// `None` if never scanned.
    pub scan: Option<FolderScan>,
}
