use std::ops::RangeInclusive;

use crate::tag_details::TagEntry;

/// Gains are in dB against ReplayGain's -18 LUFS reference; peaks are linear.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Gains {
    pub track_gain: Option<f32>,
    pub track_peak: Option<f32>,
    pub album_gain: Option<f32>,
    pub album_peak: Option<f32>,
}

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

/// R128 gains are against -23 LUFS, 5 dB below ReplayGain's reference.
const R128_OFFSET_DB: f32 = 5.0;

/// A tagged gain outside this, in dB, is a broken tag and isn't read.
const TAG_DB: RangeInclusive<f32> = -64.0..=64.0;

/// A peak tag outside this, linear, is a broken tag and isn't read: one such
/// as 32767, written as a sample value, would all but silence the track.
const TAG_PEAK: RangeInclusive<f32> = 0.0..=10.0;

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

pub(super) fn finite(number: &str) -> Option<f32> {
    number.parse::<f32>().ok().filter(|n| n.is_finite())
}
