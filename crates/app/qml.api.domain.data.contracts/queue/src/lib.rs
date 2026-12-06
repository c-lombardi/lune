//! The Queue's data contract: the port the API reads the queue and the
//! library through.
//!
//! The port deals in domain snapshots only; where the queue lives and how
//! the library is indexed is the implementation's business.

pub mod changed_listener;
pub mod queue_source;

pub use changed_listener::ChangedListener;
pub use queue_source::QueueSource;
