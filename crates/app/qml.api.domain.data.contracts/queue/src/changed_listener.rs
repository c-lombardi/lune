use std::sync::Arc;

/// Told when anything the queue's rows depend on changes: the queue, the
/// library, or which tracks are missing.
///
/// It says only that something changed; the listener re-reads the snapshot,
/// so it can never act on a half-applied change.
pub type ChangedListener = Arc<dyn Fn() + Send + Sync>;
