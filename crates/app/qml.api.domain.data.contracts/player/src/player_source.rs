use domain_player_contracts::{RepeatMode, Selection, Source, Track};

use crate::{CurrentRow, InsertAt};

/// Where the player's tracks, queue rows, and edits come from.
///
/// Every read is the state as it is now, never a cached copy: the queue
/// changes on the UI thread and the caller wants the newest one.
pub trait PlayerSource: Send + Sync {
    /// Replaces the queue with every track the main pane shows and makes
    /// `start` current; returns the slot to play. `None` before the library
    /// has loaded, or when the view is empty.
    fn replace_view(&self, start: usize) -> Option<u64>;

    /// Inserts the selection's tracks; false before the library has loaded.
    fn insert(&self, selection: &Selection, at: InsertAt) -> bool;

    /// Takes the queue's rows out.
    fn remove(&self, rows: &[usize]);

    /// Moves the queue's rows, keeping their order, to before the row now at
    /// `to`.
    fn move_to(&self, rows: &[usize], to: usize);

    /// Empties the queue, current row included.
    fn clear(&self);

    /// Makes the queue's `row` current and returns the slot to play.
    fn play_row(&self, row: usize) -> Option<u64>;

    /// Makes `slot` current, wherever its row is now.
    fn set_current_slot(&self, slot: u64) -> Option<CurrentRow>;

    /// The row playback is on.
    fn current(&self) -> Option<CurrentRow>;

    /// Makes the first row current when nothing is, and returns the slot to
    /// start from.
    fn current_or_first_slot(&self) -> Option<u64>;

    fn shuffle(&self) -> bool;

    fn set_shuffle(&self, on: bool);

    fn repeat(&self) -> RepeatMode;

    fn set_repeat(&self, repeat: RepeatMode);

    /// How far into the current slot playback had got.
    fn resume_position(&self) -> f64;

    fn set_resume_position(&self, slot: u64, seconds: f64);

    /// The library's track with `id`, if it has one.
    fn track(&self, id: i64) -> Option<Track>;

    /// The ids the selection names, in list order.
    fn track_ids(&self, selection: &Selection) -> Vec<i64>;

    /// The id at `row`, or `None` when the library doesn't have it.
    fn track_id_at(&self, source: Source, row: usize) -> Option<i64>;

    /// Appends the ids to playlist `playlist`, if it still exists.
    fn add_to_playlist(&self, playlist: i64, track_ids: &[i64]);

    /// Re-reads the queued tracks' ReplayGain from the library; whether any
    /// changed.
    fn refresh_gains(&self) -> bool;
}
