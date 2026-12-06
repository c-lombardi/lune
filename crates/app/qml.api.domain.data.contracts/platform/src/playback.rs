use std::time::Duration;

/// What the player is doing, for the system display.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Playback {
    Stopped,
    Paused(Duration),
    Playing(Duration),
}
