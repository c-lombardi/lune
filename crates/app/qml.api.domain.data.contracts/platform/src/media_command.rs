use std::time::Duration;

/// A command from the OS, such as a media key, or a click on the system
/// Now Playing display.
#[derive(Debug, Clone, PartialEq)]
pub enum MediaCommand {
    Play,
    Pause,
    Toggle,
    Next,
    Previous,
    Stop,
    /// To an absolute position.
    Seek(Duration),
    /// Relative, in seconds; negative is backward.
    SeekBy(f64),
    SetVolume(f64),
}
