use std::path::PathBuf;

/// A folder resolved on a thread of its own, sent back to the library
/// thread.
#[derive(Debug)]
pub struct Probe {
    pub(crate) folder: PathBuf,
    pub(crate) id: u64,
    pub(crate) result: std::io::Result<PathBuf>,
}
