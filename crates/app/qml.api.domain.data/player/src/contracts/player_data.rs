use lune_core::{ListTrack, Queue, TrackRef};

use crate::contracts::QueueState;

/// What the player's data reads from the session above it, and edits there.
///
/// It is state, not shaping: the view is the main pane's tracks, in row order
/// and in the shape the queue holds them, and the queue is `lune-core`'s.
/// Resolving a selection into tracks, picking slots, and deciding where an
/// edit goes is [`SessionPlayer`](crate::SessionPlayer)'s work.
///
/// The view answers with [`TrackRef`]s rather than [`ListTrack`]s: playing a
/// large view takes every row, and a whole library row per entry would copy
/// each track's tags for nothing.
///
/// The app implements it over the shared session, so this crate never depends
/// on the session's implementation.
pub trait PlayerData: Send + Sync {
    /// The main pane's tracks, in row order; `None` until the library has
    /// loaded.
    fn view(&self) -> Option<Vec<TrackRef>>;

    /// The library's track with `id`, if it has one.
    fn track(&self, id: i64) -> Option<ListTrack>;

    /// The queue as it is now, copied out under its lock.
    fn queue(&self) -> Queue;

    /// The queue's modes and where playback is, under its lock.
    fn state(&self) -> QueueState;

    /// Applies `edit` to the queue under its lock.
    fn edit_queue(&self, edit: &mut dyn FnMut(&mut Queue));

    /// Appends the ids to playlist `playlist`, if it still exists.
    fn add_to_playlist(&self, playlist: i64, track_ids: &[i64]);
}
