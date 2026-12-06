//! The GroupingBar's stored source.
//!
//! The data layer knows how the choice is written down and nothing about why
//! it was made. It reads and writes only the domain's own selection type, so
//! the storage can change without the domain or the API noticing.

pub mod file_grouping_store;

pub use file_grouping_store::FileGroupingStore;
