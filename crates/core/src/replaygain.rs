//! ReplayGain values as tags written by other programs give them. Lune only
//! reads these tags: it never analyses audio or writes tags.

use std::ops::RangeInclusive;
use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize};

use crate::Settings;
use crate::tag_details::TagEntry;

/// Gains are in dB against ReplayGain's -18 LUFS reference; peaks are linear.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Gains {
    pub track_gain: Option<f32>,
    pub track_peak: Option<f32>,
    pub album_gain: Option<f32>,
    pub album_peak: Option<f32>,
}

/// Chooses the linear gain each track plays at.
pub trait GainSource: Send + Sync {
    /// `shuffled`: whether the queue plays in shuffled order.
    fn gain(&self, gains: &Gains, shuffled: bool) -> f32;
}

/// Plays every track as it is.
pub struct Unity;

impl GainSource for Unity {
    fn gain(&self, _: &Gains, _: bool) -> f32 {
        1.0
    }
}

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

/// The gain [`ReplayGain`] plays at, as [`ReplayGainMode`] has it while on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreferredGain {
    Track,
    Album,
    /// Album gain in order, track gain shuffled.
    ByOrder,
}

/// Reads the setting as a mode, or as the on/off it was before modes: on
/// played the track gain.
pub(crate) fn deserialize_mode<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<ReplayGainMode, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Stored {
        On(bool),
        Mode(ReplayGainMode),
    }
    Ok(match Stored::deserialize(deserializer)? {
        Stored::On(true) => ReplayGainMode::Track,
        Stored::On(false) => ReplayGainMode::Off,
        Stored::Mode(mode) => mode,
    })
}

/// What the pre-amp for tracks with ReplayGain tags can be set to, in dB.
pub const PREAMP_DB: RangeInclusive<f32> = -20.0..=20.0;

/// What the gain of tracks without them can be set to, in dB. Without a
/// peak to go by, raising them could clip.
pub const UNTAGGED_DB: RangeInclusive<f32> = -20.0..=0.0;

/// Into `range`; a value that isn't a number is 0 dB.
pub fn clamp_db(db: f32, range: &RangeInclusive<f32>) -> f32 {
    if db.is_finite() {
        db.clamp(*range.start(), *range.end())
    } else {
        0.0
    }
}

/// The most a track is raised, in dB, whatever its tags say: a peak tag
/// far below the track's real peak would otherwise allow almost any gain.
const MAX_GAIN_DB: f32 = 24.0;

/// A tagged gain outside this, in dB, is a broken tag and isn't read.
const TAG_DB: RangeInclusive<f32> = -64.0..=64.0;

/// A peak tag outside this, linear, is a broken tag and isn't read: one such
/// as 32767, written as a sample value, would all but silence the track.
const TAG_PEAK: RangeInclusive<f32> = 0.0..=10.0;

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

/// [`Unity`] with ReplayGain off, else [`ReplayGain`].
pub fn gain_source(settings: &Settings) -> Arc<dyn GainSource> {
    match settings.replaygain.preferred() {
        None => Arc::new(Unity),
        Some(preferred) => Arc::new(ReplayGain {
            preferred,
            preamp_db: settings.replaygain_preamp_db,
            untagged_db: settings.replaygain_untagged_db,
        }),
    }
}

/// R128 gains are against -23 LUFS, 5 dB below ReplayGain's reference.
const R128_OFFSET_DB: f32 = 5.0;

impl Gains {
    /// When several entries hold a value, the first wins, so entries come in
    /// the order the file's tags are preferred in. A `REPLAYGAIN_*` gain wins
    /// over an `R128_*` one wherever either is.
    pub(crate) fn from_tags(tags: &[TagEntry]) -> Self {
        let first = |name: &str, parse: fn(&str) -> Option<f32>| {
            tags.iter()
                .filter(|entry| bare_key(&entry.key).eq_ignore_ascii_case(name))
                .find_map(|entry| entry.value.as_deref().and_then(parse))
        };
        Self {
            track_gain: first("REPLAYGAIN_TRACK_GAIN", parse_gain)
                .or_else(|| first("R128_TRACK_GAIN", parse_r128)),
            track_peak: first("REPLAYGAIN_TRACK_PEAK", parse_peak),
            album_gain: first("REPLAYGAIN_ALBUM_GAIN", parse_gain)
                .or_else(|| first("R128_ALBUM_GAIN", parse_r128)),
            album_peak: first("REPLAYGAIN_ALBUM_PEAK", parse_peak),
        }
    }
}

/// The name under the format's own prefix: ID3v2's `TXXX:` or an MP4
/// freeform atom's `----:<mean>:`.
fn bare_key(key: &str) -> &str {
    if let Some(name) = key.strip_prefix("TXXX:") {
        name
    } else if key.starts_with("----:") {
        key.rsplit(':').next().unwrap_or(key)
    } else {
        key
    }
}

/// Such as `-6.20 dB`, `+3.1dB` or `2`.
fn parse_gain(value: &str) -> Option<f32> {
    let value = value.trim();
    let number = value
        .len()
        .checked_sub(2)
        .filter(|&at| value.is_char_boundary(at) && value[at..].eq_ignore_ascii_case("db"))
        .map_or(value, |at| &value[..at]);
    finite(number.trim()).filter(|db| TAG_DB.contains(db))
}

fn parse_peak(value: &str) -> Option<f32> {
    finite(value.trim()).filter(|peak| TAG_PEAK.contains(peak))
}

/// A signed integer in 1/256 dB (RFC 7845).
fn parse_r128(value: &str) -> Option<f32> {
    let steps: i16 = value.trim().parse().ok()?;
    Some(f32::from(steps) / 256.0 + R128_OFFSET_DB).filter(|db| TAG_DB.contains(db))
}

fn finite(number: &str) -> Option<f32> {
    number.parse::<f32>().ok().filter(|n| n.is_finite())
}

#[cfg(test)]
#[path = "tests/replaygain_test.rs"]
mod tests;
