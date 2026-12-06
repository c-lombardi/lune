//! The WindowLayout API: the layout the domain resolves, the session values
//! it is saved with, and the store it is kept in.
//!
//! It knows no Qt and does no I/O of its own: every one of those is a port the
//! app implements, so the bridge only maps properties.

pub mod window_layout;

pub use window_layout::WindowLayout;
