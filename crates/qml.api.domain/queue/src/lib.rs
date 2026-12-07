//! The queue's rules, and nothing else: no Qt, no library database, no
//! session, no player.
//!
//! [`StandardQueueDomain`] is the only implementation; the API depends on
//! `domain-queue-contracts::QueueDomain`, so it can be swapped or faked.

pub mod standard_queue_domain;

pub use standard_queue_domain::StandardQueueDomain;
