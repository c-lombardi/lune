//! The queue's data: reads the queue and the library through [`QueueData`],
//! which the app implements over the session above it, and forwards the
//! session's changes for them.
//!
//! [`SessionQueue`] is the only implementation; the API depends on
//! `domain-data-queue-contracts::QueueSource`, so it can be swapped or faked.

mod contracts;
pub mod session_queue;

pub use contracts::QueueData;
pub use session_queue::SessionQueue;
