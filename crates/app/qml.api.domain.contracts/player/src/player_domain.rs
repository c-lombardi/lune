use crate::{NowPlaying, RepeatMode, Selection, Track};

/// The player's rules: which rows QML named, what the repeat button does, and
/// how the current track reads.
///
/// Implementations are pure: the same arguments always give the same answer,
/// with no I/O, no clock, and no state of their own.
pub trait PlayerDomain: Send + Sync {
    /// The rows QML named in the list it called `source`, or `None` when
    /// there is no list by that name.
    fn selection(&self, source: &str, rows: &[i32]) -> Option<Selection>;

    /// The mode the repeat button steps to.
    fn repeat(&self, repeat: RepeatMode) -> RepeatMode;

    /// Where a seek to `seconds` goes, or `None` when it is not a number.
    fn seek_to(&self, seconds: f64) -> Option<f64>;

    /// Where a seek by `seconds` from `position` goes, kept inside
    /// `duration`, or `None` when the result is not a number.
    fn seek_by(&self, position: f64, seconds: f64, duration: f64) -> Option<f64>;

    /// The current track as the player presents it, or `None` when it has
    /// none.
    fn now_playing(&self, track: Option<&Track>) -> Option<NowPlaying>;
}
