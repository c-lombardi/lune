use std::ops::RangeInclusive;

use super::{Gains, PreferredGain};
use crate::contracts::GainSource;

/// What the pre-amp for tracks with ReplayGain tags can be set to, in dB.
pub const PREAMP_DB: RangeInclusive<f32> = -20.0..=20.0;

/// What the gain of tracks without them can be set to, in dB. Without a
/// peak to go by, raising them could clip.
pub const UNTAGGED_DB: RangeInclusive<f32> = -20.0..=0.0;

/// The most a track is raised, in dB, whatever its tags say: a peak tag
/// far below the track's real peak would otherwise allow almost any gain.
pub(super) const MAX_GAIN_DB: f32 = 24.0;

/// Plays at the gain `preferred` picks, or the other one when the track has
/// no such tag, raised by `preamp_db`. Lune has no limiter, so it raises a
/// track at most to that gain's peak, or not at all without a peak to go by,
/// and never by more than [`MAX_GAIN_DB`]. Resampling can still overshoot
/// full scale a little. A track without either gain plays at `untagged_db`.
pub struct ReplayGain {
    pub preferred: PreferredGain,
    pub preamp_db: f32,
    pub untagged_db: f32,
}

impl GainSource for ReplayGain {
    fn gain(&self, gains: &Gains, shuffled: bool) -> f32 {
        let track = (gains.track_gain, gains.track_peak);
        let album = (gains.album_gain, gains.album_peak);
        let (first, second) = match self.preferred {
            PreferredGain::Track => (track, album),
            PreferredGain::Album => (album, track),
            PreferredGain::ByOrder if shuffled => (track, album),
            PreferredGain::ByOrder => (album, track),
        };
        let (db, peak) = match (first, second) {
            ((Some(db), peak), _) | (_, (Some(db), peak)) => (db + self.preamp_db, peak),
            _ => (self.untagged_db, None),
        };
        // A peak of 0 would allow any gain.
        let limit = peak.filter(|&p| p > 0.0).map_or(1.0, f32::recip);
        10f32.powf(db.min(MAX_GAIN_DB) / 20.0).min(limit)
    }
}
