use domain_data_player_contracts::TransportStatus;

use crate::{CurrentTrack, Outgoing, PlaybackUpdate, PlayerState};

/// What the QML bridge may ask the Player API.
///
/// Every call that changes what plays returns an [`Outgoing`]: the API makes
/// the decisions and the bridge hands its instructions to the audio output.
/// The API knows no Qt and no engine type, so the bridge stays the only place
/// the two meet.
pub trait PlayerApi: Send + Sync {
    /// Plays row `row` of `source`: from the main pane, replaces the queue
    /// with the whole view and starts there; from the queue, plays that row.
    fn play(&self, source: &str, row: i32) -> Outgoing;

    /// Inserts the rows' tracks after the current track.
    fn play_next(&self, source: &str, rows: &[i32]) -> Outgoing;

    /// Appends the rows' tracks to the queue.
    fn add_to_queue(&self, source: &str, rows: &[i32]) -> Outgoing;

    /// Appends the rows' tracks to playlist `playlist`, an id as text.
    fn add_to_playlist(&self, source: &str, rows: &[i32], playlist: &str);

    /// The rows' track ids, in list order.
    fn track_ids(&self, source: &str, rows: &[i32]) -> Vec<i64>;

    /// The track at `row`, or -1 when the library doesn't have it.
    fn track_id(&self, source: &str, row: i32) -> i64;

    fn remove_queue_rows(&self, rows: &[i32]) -> Outgoing;

    /// Moves the queue's `rows`, keeping their order, to before the row now
    /// at `to`.
    fn move_queue_rows(&self, rows: &[i32], to: i32) -> Outgoing;

    fn clear_queue(&self) -> Outgoing;

    fn set_shuffle(&self, on: bool) -> Outgoing;

    /// Steps to the next repeat mode: off, all, one, and off again.
    fn cycle_repeat(&self) -> Outgoing;

    /// Pauses a playing or paused output, and starts the current row when it
    /// is stopped. `status` is the output's last report, so the API needs no
    /// engine of its own.
    fn toggle_pause(&self, status: &TransportStatus) -> Outgoing;

    fn seek(&self, seconds: f64) -> Outgoing;

    /// Seeks by `seconds` from `position_secs`, kept inside the track's
    /// `duration_secs`.
    fn seek_by(&self, seconds: f64, position_secs: f64, duration_secs: f64) -> Outgoing;

    /// Sets the level, unmuting; returns the level the output plays at.
    fn set_volume(&self, level: f64) -> Outgoing;

    fn toggle_mute(&self) -> Outgoing;

    /// The mode flags, the row, and the volume.
    fn state(&self) -> PlayerState;

    /// The current track, as the queue and library have it now.
    fn current_track(&self) -> CurrentTrack;

    /// The queue was edited outside the player: tell the output and save it.
    fn queue_edited(&self) -> Outgoing;

    /// The library reloaded: show the current track again, and re-read the
    /// queued tracks' gains.
    fn catalog_changed(&self) -> Outgoing;

    /// Takes the audio output's status: publishes a new track, saves where
    /// playback is, and returns what QML should now show.
    fn status(&self, status: &TransportStatus) -> PlaybackUpdate;
}
