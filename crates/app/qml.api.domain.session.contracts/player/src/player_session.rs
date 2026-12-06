use session_state_contracts::Save;

/// What the Player API reads and writes in the session the whole UI shares.
///
/// Implementations are thread-safe: the player is called on the Qt thread
/// and the library writer reads the same state from its own.
pub trait PlayerSession: Send + Sync {
    /// The level (0.0 to 1.0) and whether it is muted, as the last run left
    /// them until the user changes them.
    fn volume(&self) -> (f64, bool);

    /// Remembers the volume and mute, so the next run starts with them.
    fn set_volume(&self, level: f64, muted: bool);

    /// Saves the queue, or only its cursor, on the library writer.
    fn save(&self, save: Save);

    /// Tells the queue pane its contents, order, or shuffle changed.
    fn queue_edited(&self);

    /// Playback moved to another track: saves the cursor, and counts the
    /// play when the library knows the track.
    fn track_changed(&self, track_id: Option<i64>);

    /// Makes `track_id` the track the views mark, or clears the mark.
    fn set_now_playing(&self, track_id: Option<i64>);

    /// Makes `row` the queue row the queue pane marks.
    fn current_row_changed(&self, row: Option<usize>);
}
