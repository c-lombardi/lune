//! Startup's rules, with no Qt and no I/O of its own: every effect is a port
//! the app implements, and the order they happen in lives here.

pub mod standard_startup;

pub use standard_startup::StandardStartup;
