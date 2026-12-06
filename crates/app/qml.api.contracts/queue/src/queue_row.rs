/// One row the queue pane shows, as the bridge reads it.
///
/// `missing` says the file is gone, so playback will skip it. A track the
/// library dropped entirely shows its placeholder title instead, and is not
/// marked: it is not a pending file, it is simply no longer known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueRow {
    pub title: String,
    pub artist: Option<String>,
    pub duration_ms: Option<u64>,
    pub art_id: Option<i64>,
    pub missing: bool,
}
