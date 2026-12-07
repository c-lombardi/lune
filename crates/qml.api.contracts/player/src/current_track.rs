use crate::NowPlayingView;

/// The queue's current track, whether or not it plays.
///
/// `view` is `None` when nothing is current, or when the library no longer
/// has the track; `track_id` is the queued id either way, so the views can
/// keep marking the slot.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct CurrentTrack {
    pub track_id: Option<i64>,
    pub queue_index: Option<usize>,
    /// The album's cover, when the track has one.
    pub art_id: Option<i64>,
    pub view: Option<NowPlayingView>,
}
