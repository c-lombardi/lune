//! The main pane's columns: which exist, in what order, and how they show.
//!
//! [`StandardColumnsDomain`] is the table Lune ships with; the API depends on
//! `domain-columns-contracts::ColumnsDomain`, so it can be swapped or faked.

pub mod standard_columns_domain;

pub use standard_columns_domain::StandardColumnsDomain;
