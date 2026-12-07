//! The real queue lives in `core`/`app`; the engine only needs
//! [`PlayQueue`](crate::PlayQueue). Whenever the queue is edited, call
//! [`Player::queue_changed`](crate::Player::queue_changed) so a pre-buffered
//! next track that is no longer next gets dropped.

mod vec_queue;

pub use crate::{EntryId, QueueEntry};
pub use vec_queue::VecQueue;
