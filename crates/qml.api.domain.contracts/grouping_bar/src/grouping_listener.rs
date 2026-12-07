use std::sync::Arc;

use crate::Selection;

/// Told each time the session's chosen source changes, and once with the
/// current one when it subscribes.
pub type GroupingListener = Arc<dyn Fn(Selection) + Send + Sync>;
