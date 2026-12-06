/// The gain [`ReplayGain`](super::ReplayGain) plays at, as
/// [`ReplayGainMode`](super::ReplayGainMode) has it while on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreferredGain {
    Track,
    Album,
    /// Album gain in order, track gain shuffled.
    ByOrder,
}
