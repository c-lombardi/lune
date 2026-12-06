//! What the columns' rules give their callers.
//!
//! [`ColumnSpec`] is one column as the domain defines it; [`ColumnsDomain`]
//! is what the API and the window layout ask about them. The values are plain
//! Rust, so the rules can be swapped or faked.
//!
//! One type (or trait) per file, re-exported here.

pub mod column_spec;
pub mod columns_domain;

pub use column_spec::ColumnSpec;
pub use columns_domain::ColumnsDomain;
