//! What the `Library` singleton shows for one of the library's folders.

/// A folder as one object in `Library.folders`: its path as shown, when it
/// was last scanned, and how long its last scans took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderView {
    /// The path as QML shows it, which it passes back to remove the folder.
    pub path: String,
    /// The last scan's time, in milliseconds since the Unix epoch; `None`
    /// if it has never been scanned.
    pub last_scanned_ms: Option<i64>,
    /// A sentence on how long its last quick and thorough scans took;
    /// `None` until one was timed.
    pub scan_times: Option<String>,
}
