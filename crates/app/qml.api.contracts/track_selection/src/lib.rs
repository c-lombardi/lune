//! What the `TrackSelection` API gives the QML bridge: the selection's state,
//! and the calls the track lists make on it, as plain Rust values.
//!
//! [`SelectionState`] lives in [`selection_state`]; [`TrackSelectionApi`] in
//! [`track_selection_api`]. [`DropLine`] is the domain's own value
//! (`domain-track-selection-contracts`), re-exported so the trait and the
//! bridge name it once.
//!
//! One type (or trait) per file, re-exported here.

pub mod selection_state;
pub mod track_selection_api;

pub use domain_track_selection_contracts::DropLine;
pub use selection_state::SelectionState;
pub use track_selection_api::TrackSelectionApi;
