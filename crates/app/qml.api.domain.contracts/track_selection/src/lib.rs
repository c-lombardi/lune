//! What the selection's rules give their callers.
//!
//! [`Selection`] is the rows a list has selected; [`DropLine`] is where a drop
//! would land; [`TrackSelectionDomain`] is what the API asks to change one.
//! The values are plain Rust, so the rules can be swapped or faked.
//!
//! One type (or trait) per file, re-exported here.

pub mod drop_line;
pub mod selection;
pub mod track_selection_domain;

pub use drop_line::DropLine;
pub use selection::Selection;
pub use track_selection_domain::TrackSelectionDomain;
