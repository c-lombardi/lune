//! The Player's data contract: the port the API reads and edits the queue
//! and the library through, and the status it takes back from the audio
//! output.
//!
//! The port deals in the player's own model; where the queue lives and how
//! the library is indexed is the implementation's business. The engine's
//! status is copied into [`TransportStatus`] there too, so nothing above this
//! layer names an engine type.
//!
//! One type (or trait) per file, re-exported here.

pub mod current_row;
pub mod insert_at;
pub mod playback_state;
pub mod player_source;
pub mod transport_status;

pub use current_row::CurrentRow;
pub use insert_at::InsertAt;
pub use playback_state::PlaybackState;
pub use player_source::PlayerSource;
pub use transport_status::TransportStatus;
