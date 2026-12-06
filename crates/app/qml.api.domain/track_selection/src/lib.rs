//! The selection's rules: which rows a click, a range, or a drop selects.
//!
//! [`StandardTrackSelectionDomain`] is the only implementation; the API
//! depends on `domain-track-selection-contracts::TrackSelectionDomain`, so it
//! can be swapped or faked.

pub mod standard_track_selection_domain;

pub use standard_track_selection_domain::StandardTrackSelectionDomain;
