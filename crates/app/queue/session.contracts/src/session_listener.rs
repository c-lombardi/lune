use std::sync::Arc;

/// Told the queue's current row each time it changes, and once with the
/// current one when subscribing.
///
/// The row, not the queue: what the rows look like is the API's answer, and
/// a listener that wants it asks for it then, which keeps the two from
/// disagreeing.
pub type SessionListener = Arc<dyn Fn(Option<usize>) + Send + Sync>;
