use std::time::Duration;

use crate::{QueueEntry, Result, Status};

/// The audio engine as its callers drive it.
///
/// Opening an output is the engine's own concern: callers get a player from
/// the engine's constructor and then send it only these commands.
pub trait AudioPlayer: Send {
    fn play(&self, entry: QueueEntry) -> Result<()>;
    fn play_from(&self, entry: QueueEntry, position: Duration) -> Result<()>;
    fn pause(&self);
    fn resume(&self);
    fn toggle_pause(&self);
    fn stop(&self) -> Result<()>;
    fn seek(&self, position: Duration) -> Result<()>;
    fn next(&self) -> Result<()>;
    fn previous(&self) -> Result<()>;
    /// Call after any queue edit.
    fn queue_changed(&self) -> Result<()>;
    /// Call when the queue makes its entries with other gains.
    fn regain(&self) -> Result<()>;
    fn set_gapless(&self, gapless: bool) -> Result<()>;
    fn set_volume(&self, volume: f32);
    fn status(&self) -> Status;
}
