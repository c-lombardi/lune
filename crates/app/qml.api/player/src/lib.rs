//! The Player API: resolves a cue through the domain, edits the queue and
//! reads the library through the data layer, and remembers what playback is
//! doing in the session. It knows no Qt and no engine type; the bridge hands
//! its instructions to the audio output and the app wires the ports in.
//!
//! Its responsibility is orchestration, not rules: it asks the domain what a
//! control means and which rows QML named, tells the source what to do, and
//! tells the session what to save and publish.

pub mod player;

pub use player::Player;
