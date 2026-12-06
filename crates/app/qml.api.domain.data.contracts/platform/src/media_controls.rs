use crate::{NowPlaying, Playback};

/// The OS media controls, behind which each platform's library sits.
pub trait MediaControls {
    fn set_now_playing(&mut self, now: &NowPlaying);
    fn set_playback(&mut self, playback: Playback);
    fn set_volume(&mut self, volume: f64);
}
