//! The Queue API: resolves the queue through the domain, remembers the row
//! through the session, and reads the library through the data layer. It
//! knows no Qt and no engine types; the app wires those in.

pub mod queue;

pub use queue::Queue;
