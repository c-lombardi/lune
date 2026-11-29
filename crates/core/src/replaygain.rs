//! ReplayGain values as tags written by other programs give them. Lune only
//! reads these tags: it never analyses audio or writes tags.

use std::sync::Arc;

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

/// Plays at the track gain, never past full scale at the track's peak, since
/// Lune has no limiter. A track without a track gain plays as it is.
pub struct ReplayGain;

impl GainSource for ReplayGain {
    fn gain(&self, gains: &Gains, _: bool) -> f32 {
        let Some(db) = gains.track_gain else {
            return 1.0;
        };
        let limit = gains.track_peak.map_or(f32::INFINITY, f32::recip);
        10f32.powf(db / 20.0).min(limit)
    }
}

/// [`ReplayGain`] with the setting on, else [`Unity`].
pub fn gain_source(settings: &Settings) -> Arc<dyn GainSource> {
    if settings.replaygain {
        Arc::new(ReplayGain)
    } else {
        Arc::new(Unity)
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
    finite(number.trim())
}

fn parse_peak(value: &str) -> Option<f32> {
    finite(value.trim()).filter(|peak| *peak >= 0.0)
}

/// A signed integer in 1/256 dB (RFC 7845).
fn parse_r128(value: &str) -> Option<f32> {
    let steps: i16 = value.trim().parse().ok()?;
    Some(f32::from(steps) / 256.0 + R128_OFFSET_DB)
}

fn finite(number: &str) -> Option<f32> {
    number.parse::<f32>().ok().filter(|n| n.is_finite())
}

#[cfg(test)]
#[path = "tests/replaygain_test.rs"]
mod tests;
