//! The Columns API: turns the domain's table into the values QML reads.
//!
//! It holds no table of its own: every column comes from
//! `domain-columns-contracts::ColumnsDomain`, which the app supplies. It
//! knows no Qt; the bridge turns its values into `QVariant`s.

pub mod columns;

pub use columns::Columns;
