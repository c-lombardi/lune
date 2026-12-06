use std::sync::Arc;

/// Told that the queue's view may have changed — a queue edit, the library
/// reloading, or the player moving to another row.
///
/// It carries nothing: the listener asks [`QueueApi::view`](crate::QueueApi::view)
/// for the view as it is then, so it never draws a stale one.
pub type QueueListener = Arc<dyn Fn() + Send + Sync>;
