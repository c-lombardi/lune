//! What the window layout needs from the session: [`WindowLayoutSession`].
//!
//! The layout's state is the app's shared session, not a state of this
//! feature's own, so the port is declared here and the app implements it at
//! the composition root.
//!
//! One type (or trait) per file, re-exported here.

pub mod window_layout_session;

pub use window_layout_session::WindowLayoutSession;
