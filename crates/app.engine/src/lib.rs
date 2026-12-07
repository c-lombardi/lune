//! The app's side of the audio engine boundary.
//!
//! Everything above this crate talks to [`AudioPlayer`] and the engine's value
//! types; only this crate names the engine implementation, constructs its
//! `Player`, and asks it for the output devices. The engine itself only knows
//! [`PlayQueue`], which the app implements.

use std::sync::Arc;

use lune_engine::Player;

pub use app_engine_contracts::*;

/// Opens the engine's player over `queue`, or explains why it couldn't.
pub fn open(config: PlayerConfig, queue: Arc<dyn PlayQueue>) -> Result<Box<dyn AudioPlayer>> {
    Player::new(config, queue).map(|player| Box::new(player) as Box<dyn AudioPlayer>)
}

/// The connected output devices.
pub fn output_devices() -> Vec<OutputDevice> {
    lune_engine::output_devices()
}
