use crate::{DropLine, SelectionState};

/// The selection's API: what QML reads, and what its clicks do.
pub trait TrackSelectionApi: Send + Sync {
    /// How many rows are selected, the revision, and the stamp, as they are
    /// now.
    fn state(&self) -> SelectionState;

    /// A click on `row`: plain selects it, Shift extends from the anchor,
    /// Ctrl toggles it. Returns the state after it.
    fn click(&self, row: usize, extend: bool, toggle: bool) -> SelectionState;

    /// A plain click on `row` that leaves what is already selected alone.
    fn keep(&self, row: usize) -> SelectionState;

    /// Selects `count` rows from `start` on.
    fn select_range(&self, start: usize, count: usize) -> SelectionState;

    /// Selects nothing.
    fn clear(&self) -> SelectionState;

    /// Whether `row` is selected.
    fn contains(&self, row: usize) -> bool;

    /// The selected rows, in order.
    fn rows(&self) -> Vec<usize>;

    /// The rows a drag of `row` carries: the selection when `row` is in it.
    fn dragged(&self, row: usize) -> Vec<usize>;

    /// Where the drop line goes for `row`.
    fn drop_line(&self, row: usize, last_row: Option<usize>, drop_row: Option<usize>) -> DropLine;
}
