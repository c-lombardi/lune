//! The GroupingBar API.
//!
//! Its responsibility is orchestration, not rules: it asks the domain what a
//! tab means, tells the session to remember the choice, and tells the data
//! layer to persist it. It depends only on the four contract crates, so the
//! domain, session, and store implementations are supplied by the app, the
//! composition root.

pub mod grouping_bar;

pub use grouping_bar::GroupingBar;
