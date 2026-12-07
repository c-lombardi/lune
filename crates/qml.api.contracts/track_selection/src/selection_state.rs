//! What `TrackSelection.qml` reads after the selection changes.

/// The selection's public state: how many rows are selected, a revision that
/// grows with every change (so QML bindings on `contains` update), and when
/// they were last selected.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SelectionState {
    pub count: i32,
    pub revision: i32,
    /// A number that grows across every selection in the app; 0 while
    /// nothing is selected.
    pub selected_at: i64,
}
