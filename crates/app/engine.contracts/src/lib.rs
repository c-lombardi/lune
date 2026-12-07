//! What the app asks of the audio engine, and what the engine asks of the
//! queue it plays.
//!
//! The engine owns decoding, resampling, output, and gapless transitions; its
//! callers own what a queue is. [`AudioPlayer`] is the port the app drives,
//! [`PlayQueue`] is the port the engine reads, and the value types they pass
//! live here with no Qt and no engine implementation.

mod audio_player;
mod engine_error;
mod entry_id;
mod output_device;
mod output_kind;
mod play_queue;
mod playback_state;
mod player_config;
mod queue_entry;
mod status;

pub use audio_player::AudioPlayer;
pub use engine_error::{BoxError, EngineError, Result};
pub use entry_id::EntryId;
pub use output_device::OutputDevice;
pub use output_kind::OutputKind;
pub use play_queue::PlayQueue;
pub use playback_state::PlaybackState;
pub use player_config::PlayerConfig;
pub use queue_entry::QueueEntry;
pub use status::Status;
