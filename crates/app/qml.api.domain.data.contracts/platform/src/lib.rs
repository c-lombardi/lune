//! The contracts between the player and the OS media controls.
//!
//! The player sends a [`MediaControls`] implementation a [`NowPlaying`], a
//! [`Playback`], and a volume; the OS sends back a [`MediaCommand`]. Each
//! type lives in the file named after it, so the player and the platform
//! code depend on the contract rather than on each other, or on `souvlaki`.

pub mod media_command;
pub mod media_controls;
pub mod now_playing;
pub mod playback;

pub use media_command::MediaCommand;
pub use media_controls::MediaControls;
pub use now_playing::NowPlaying;
pub use playback::Playback;
