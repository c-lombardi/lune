/// The bits of the player QML reads besides the track: its modes, the row it
/// is on, and the volume.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct PlayerState {
    pub shuffle: bool,
    /// What QML reads as `Player.repeat`: 0 off, 1 all, 2 one.
    pub repeat: i32,
    pub queue_index: Option<usize>,
    /// The level, 0.0 to 1.0, whether or not it is muted.
    pub volume: f64,
    pub muted: bool,
}
