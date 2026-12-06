//! The Queue API's contract: exactly what the QML bridge may read and call.
//!
//! The bridge depends on this crate, not on the API implementation, so the
//! API can be replaced without touching the Qt layer. The values are plain
//! Rust; the bridge turns them into `QVariant`s.
//!
//! One type (or trait) per file, re-exported here.

pub mod queue_api;
pub mod queue_listener;
pub mod queue_row;
pub mod queue_view;

pub use queue_api::QueueApi;
pub use queue_listener::QueueListener;
pub use queue_row::QueueRow;
pub use queue_view::QueueView;
