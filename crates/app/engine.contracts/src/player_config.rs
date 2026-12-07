use std::time::Duration;

use crate::OutputKind;

#[derive(Debug, Clone, PartialEq)]
pub struct PlayerConfig {
    pub output: OutputKind,
    /// Audio buffered ahead of the device. Larger survives longer stalls,
    /// such as a sleeping disk waking to open the next track; it does not
    /// delay pause, seek, or skip (stale audio is discarded).
    pub buffer: Duration,
    /// Off, the next track is opened only after the current one has played
    /// out, as players that don't do gapless playback do.
    pub gapless: bool,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            output: OutputKind::Device { preferred: None },
            buffer: Duration::from_secs(5),
            gapless: true,
        }
    }
}
