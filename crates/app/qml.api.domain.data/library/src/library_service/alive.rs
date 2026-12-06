use std::sync::Mutex;
use std::time::Instant;

/// When a running scan last came back from its folder, or `None` while it
/// waits for the writer, which doesn't count against it.
pub(crate) struct Alive(pub(crate) Mutex<Option<Instant>>);
