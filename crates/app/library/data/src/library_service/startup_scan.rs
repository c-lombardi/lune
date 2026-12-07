use std::time::Duration;

use lune_core::ScanMode;

#[derive(Debug, Clone, Copy)]
pub struct StartupScan {
    pub mode: ScanMode,
    /// A quick scan of a folder is made thorough when its last thorough scan
    /// is older than this, or there was none.
    pub thorough_every: Option<Duration>,
}
