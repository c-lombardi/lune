//! The TrackSelection API: the rows a list has selected, and the stamp that
//! orders the app's selections.
//!
//! It holds the state and asks the domain what each edit means; it knows no
//! Qt and no list model, which the app supplies.

pub mod track_selection;

pub use track_selection::TrackSelection;
