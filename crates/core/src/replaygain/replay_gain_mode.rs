use serde::{Deserialize, Serialize};

use super::PreferredGain;

/// Which of a track's gains it plays at.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplayGainMode {
    /// Every track plays as it is.
    #[default]
    Off,
    Track,
    Album,
    /// Album gain while the queue plays in order, track gain while it is
    /// shuffled.
    ByOrder,
}

impl ReplayGainMode {
    pub const ALL: [Self; 4] = [Self::Off, Self::Track, Self::Album, Self::ByOrder];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&m| m == self).unwrap_or(0)
    }

    /// An index out of range is [`ReplayGainMode::Off`].
    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or_default()
    }

    /// `None` while off.
    pub fn preferred(self) -> Option<PreferredGain> {
        match self {
            Self::Off => None,
            Self::Track => Some(PreferredGain::Track),
            Self::Album => Some(PreferredGain::Album),
            Self::ByOrder => Some(PreferredGain::ByOrder),
        }
    }
}
