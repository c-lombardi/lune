//! The player's rules, and nothing else: no Qt, no engine, no library
//! database, no session.
//!
//! [`StandardPlayerDomain`] is the only implementation; the API depends on
//! `domain-player-contracts::PlayerDomain`, so it can be swapped or faked.

pub mod standard_player_domain;

pub use standard_player_domain::StandardPlayerDomain;
