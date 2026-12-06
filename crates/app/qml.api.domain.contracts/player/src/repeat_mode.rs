/// What plays after the end of a track, in the order the repeat button steps
/// through them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RepeatMode {
    /// The next track; playback stops after the last.
    #[default]
    Off,
    /// The next track; after the last, the first.
    All,
    /// The same track again. Skipping goes on as with [`RepeatMode::All`].
    One,
}

impl RepeatMode {
    pub const ALL: [Self; 3] = [Self::Off, Self::All, Self::One];

    /// The one after this, for a button that steps through them.
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }

    /// What QML reads as `Player.repeat`.
    pub const fn index(self) -> i32 {
        match self {
            Self::Off => 0,
            Self::All => 1,
            Self::One => 2,
        }
    }

    /// [`RepeatMode::Off`] for one this version doesn't have.
    pub fn from_index(index: i64) -> Self {
        usize::try_from(index)
            .ok()
            .and_then(|index| Self::ALL.get(index).copied())
            .unwrap_or_default()
    }
}
