//! The app's view of the session state: the state lives in
//! `crates/app/qml.api.domain.session/bench+library+player+preferences+queue+startup+window_layout`, and this module adds the Qt-side
//! pieces it needs — its changes delivered on the Qt thread, and the library
//! writer as its save sink — and what the library writer reads back from it.

pub use session_state::*;

use std::pin::Pin;

use cxx_qt::{CxxQtThread, Threading};

use crate::api::domain::data::library::SessionSaves;
use crate::api::domain::data::library::writer::Writes;

/// Calls `changed` on `qt_thread`'s object with each `change`. It is
/// queued, so it never runs inside another object's update.
pub fn on_change<T: Threading + 'static>(
    qt_thread: CxxQtThread<T>,
    change: Change,
    changed: fn(Pin<&mut T>),
) {
    subscribe(change, move || {
        // An error means the object is gone (the app is quitting).
        let _ = qt_thread.queue(changed);
    });
}

/// Where the session sends its saves: the library writer's.
pub fn set_writes(writes: Writes) {
    session_state::set_save_sink(Box::new(writes));
}

/// The session, as the library writer reads it to save the queue, and as
/// where a save that failed is shown.
pub struct SessionForWriter;

impl SessionSaves for SessionForWriter {
    fn snapshot(&self) -> lune_core::QueueSnapshot {
        lock_queue().snapshot()
    }

    fn cursor(&self) -> lune_core::QueueCursor {
        lock_queue().cursor_state()
    }

    fn report(&self, message: &str) {
        report_error(message);
    }
}
