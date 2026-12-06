//! What the `Player` API gives the QML bridge: the calls the views make, the
//! values they read back, and the instructions the bridge carries out on the
//! audio output — in the order [`Outgoing::apply`] states.
//!
//! The bridge depends on this crate, not on the API implementation, so the
//! API can be replaced without touching the Qt layer. The values are plain
//! Rust; the bridge turns them into `QVariant`s.
//!
//! One type (or trait) per file, re-exported here.

pub mod audio_output;
pub mod current_track;
pub mod now_playing_view;
pub mod outgoing;
pub mod playback_update;
pub mod player_api;
pub mod player_state;

pub use audio_output::AudioOutput;
pub use current_track::CurrentTrack;
pub use now_playing_view::NowPlayingView;
pub use outgoing::Outgoing;
pub use playback_update::PlaybackUpdate;
pub use player_api::PlayerApi;
pub use player_state::PlayerState;
