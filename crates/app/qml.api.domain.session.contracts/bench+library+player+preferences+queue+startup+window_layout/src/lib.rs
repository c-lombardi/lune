//! The contracts between the session state, the APIs, the library writer,
//! and the Qt bridge.
//!
//! The session owns the state the QML-created objects use. Things that
//! talk to it name what they want in these types and never reach into the
//! session's own structures. Each type lives in the file named after it.

pub mod change;
pub mod listed;
pub mod save;
pub mod save_sink;

pub use change::Change;
pub use listed::Listed;
pub use save::Save;
pub use save_sink::SaveSink;
