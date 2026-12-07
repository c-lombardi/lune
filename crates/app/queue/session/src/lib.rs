//! The queue's session state: which row the player is on, and the listeners
//! it publishes changes to.
//!
//! [`SharedQueueSession`] is the only implementation; the API depends on
//! `session-queue-contracts::QueueSession`, so it can be swapped or faked.

pub mod shared_queue_session;

pub use shared_queue_session::SharedQueueSession;
