//! The Player domain's contract: the model the player's rules work in, and
//! the port the API calls them through.
//!
//! Nothing here knows about QML, Qt, the library database, the session, the
//! audio engine, or `lune-core`. The domain implementation ([`domain_player`])
//! owns the rules: which rows QML named, what the repeat button does next,
//! where a seek goes, and how the current track reads. The API depends on
//! [`PlayerDomain`], never on the implementation.
//!
//! One type (or trait) per file, re-exported here.

pub mod now_playing;
pub mod player_domain;
pub mod repeat_mode;
pub mod selection;
pub mod source;
pub mod track;
pub mod volume;

pub use now_playing::NowPlaying;
pub use player_domain::PlayerDomain;
pub use repeat_mode::RepeatMode;
pub use selection::Selection;
pub use source::Source;
pub use track::Track;
pub use volume::Volume;
