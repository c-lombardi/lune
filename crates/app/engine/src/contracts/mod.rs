//! The ports the engine's logic requires, kept apart from the types that
//! satisfy them: a contract is what the engine needs from someone else, and
//! each implementation of it is its own file beside this directory.

mod play_queue;

pub use play_queue::PlayQueue;
