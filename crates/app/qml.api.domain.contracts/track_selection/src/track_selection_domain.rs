use crate::{DropLine, Selection};

/// The selection's rules: what a click, a range, a drag, or a drop does to
/// it.
pub trait TrackSelectionDomain: Send + Sync {
    /// `selection` after a click on `row`: plain selects it, Shift extends
    /// from the anchor, Ctrl toggles it.
    fn click(&self, selection: &Selection, row: usize, extend: bool, toggle: bool) -> Selection;

    /// `selection` after a plain click on `row` that leaves what is already
    /// selected alone.
    fn keep(&self, selection: &Selection, row: usize) -> Selection;

    /// `selection` after selecting `count` rows from `start` on.
    fn select_range(&self, selection: &Selection, start: usize, count: usize) -> Selection;

    /// The rows a drag from `row` carries: the selection when `row` is in it.
    fn dragged(&self, selection: &Selection, row: usize) -> Vec<usize>;

    /// Where the drop line goes for `row`.
    fn drop_line(&self, row: usize, last_row: Option<usize>, drop_row: Option<usize>) -> DropLine;
}
