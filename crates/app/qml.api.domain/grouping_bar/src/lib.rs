//! The GroupingBar's business rules.
//!
//! This crate owns the answer to "which tabs does the bar have, and what does
//! choosing one mean?". It is the only place those rules live. It depends on
//! the domain contract alone: no QML, no Qt, no session, no storage, no
//! database, so it is tested directly and can be reused by any caller.

pub mod standard_grouping_domain;

pub use standard_grouping_domain::StandardGroupingDomain;
