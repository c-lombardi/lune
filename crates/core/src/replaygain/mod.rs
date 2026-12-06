//! ReplayGain values as tags written by other programs give them. Lune only
//! reads these tags: it never analyses audio or writes tags.

mod clamp_db;
mod gain_source;
mod gains;
mod preferred_gain;
mod replay_gain;
mod replay_gain_mode;
mod unity;

pub use clamp_db::clamp_db;
pub use gain_source::gain_source;
pub use gains::Gains;
pub use preferred_gain::PreferredGain;
pub use replay_gain::{PREAMP_DB, ReplayGain, UNTAGGED_DB};
pub use replay_gain_mode::ReplayGainMode;
pub use unity::Unity;

#[cfg(test)]
use crate::GainSource;
#[cfg(test)]
use crate::Settings;
#[cfg(test)]
use crate::tag_details::TagEntry;
#[cfg(test)]
use replay_gain::MAX_GAIN_DB;

#[cfg(test)]
#[path = "../tests/replaygain_test.rs"]
mod tests;
