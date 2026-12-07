use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, PoisonError};

use api_track_selection_contracts::{SelectionState, TrackSelectionApi};
use domain_track_selection_contracts::{DropLine, Selection, TrackSelectionDomain};

/// A stamp for each edit that leaves rows selected, so the pane edited last
/// is known. App-wide: two panes share it.
static SELECTIONS: AtomicI64 = AtomicI64::new(0);

/// What the selection is now, and the state QML reads.
#[derive(Debug, Clone, Default)]
struct Held {
    rows: Selection,
    revision: i32,
    selected_at: i64,
}

impl Held {
    fn state(&self) -> SelectionState {
        SelectionState {
            count: i32::try_from(self.rows.len()).unwrap_or(i32::MAX),
            revision: self.revision,
            selected_at: self.selected_at,
        }
    }
}

/// One track list's selection, wired to its domain.
pub struct TrackSelection {
    domain: Box<dyn TrackSelectionDomain>,
    held: Mutex<Held>,
}

impl TrackSelection {
    pub fn new(domain: Box<dyn TrackSelectionDomain>) -> Self {
        Self {
            domain,
            held: Mutex::default(),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Applies `edit` and returns the state after it; an edit that changes
    /// nothing leaves the revision and the stamp alone.
    fn edit(&self, edit: impl FnOnce(&Selection) -> Selection) -> SelectionState {
        let mut held = self.lock();
        let edited = edit(&held.rows);
        if edited == held.rows {
            return held.state();
        }
        held.rows = edited;
        held.revision = held.revision.wrapping_add(1);
        held.selected_at = if held.rows.is_empty() {
            0
        } else {
            SELECTIONS.fetch_add(1, Ordering::Relaxed) + 1
        };
        held.state()
    }
}

impl TrackSelectionApi for TrackSelection {
    fn state(&self) -> SelectionState {
        self.lock().state()
    }

    fn click(&self, row: usize, extend: bool, toggle: bool) -> SelectionState {
        self.edit(|rows| self.domain.click(rows, row, extend, toggle))
    }

    fn keep(&self, row: usize) -> SelectionState {
        self.edit(|rows| self.domain.keep(rows, row))
    }

    fn select_range(&self, start: usize, count: usize) -> SelectionState {
        self.edit(|rows| self.domain.select_range(rows, start, count))
    }

    fn clear(&self) -> SelectionState {
        self.edit(|_| Selection::default())
    }

    fn contains(&self, row: usize) -> bool {
        self.lock().rows.contains(row)
    }

    fn rows(&self) -> Vec<usize> {
        self.lock().rows.rows().collect()
    }

    fn dragged(&self, row: usize) -> Vec<usize> {
        let held = self.lock();
        self.domain.dragged(&held.rows, row)
    }

    fn drop_line(&self, row: usize, last_row: Option<usize>, drop_row: Option<usize>) -> DropLine {
        self.domain.drop_line(row, last_row, drop_row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn selection() -> TrackSelection {
        TrackSelection::new(Box::new(
            domain_track_selection::StandardTrackSelectionDomain,
        ))
    }

    #[test]
    fn nothing_is_selected_at_first() {
        let state = selection().state();
        assert_eq!(state.count, 0);
        assert_eq!(state.selected_at, 0);
    }

    #[test]
    fn a_click_selects_the_row_and_grows_the_revision() {
        let selection = selection();
        let state = selection.click(2, false, false);
        assert_eq!(state.count, 1);
        assert_eq!(state.revision, 1);
        assert!(state.selected_at > 0);
        assert_eq!(selection.rows(), [2]);
    }

    #[test]
    fn selecting_the_same_row_again_keeps_the_revision() {
        let selection = selection();
        let first = selection.click(2, false, false);
        let again = selection.keep(2);
        assert_eq!(again.revision, first.revision);
        assert_eq!(again.selected_at, first.selected_at);
    }

    #[test]
    fn clearing_leaves_no_stamp() {
        let selection = selection();
        selection.click(2, false, false);
        let state = selection.clear();
        assert_eq!(state.count, 0);
        assert_eq!(state.selected_at, 0);
        assert!(selection.rows().is_empty());
    }

    #[test]
    fn a_later_selection_in_another_pane_has_the_later_stamp() {
        let (first, second) = (selection(), selection());
        let earlier = first.click(0, false, false);
        let later = second.click(1, false, false);
        assert!(later.selected_at > earlier.selected_at);
    }

    #[test]
    fn a_drag_of_a_selected_row_carries_the_selection() {
        let selection = selection();
        selection.select_range(1, 3);
        assert_eq!(selection.dragged(2), [1, 2, 3]);
        assert_eq!(selection.dragged(9), [9]);
    }

    #[test]
    fn the_drop_line_comes_from_the_domain() {
        let selection = selection();
        assert_eq!(selection.drop_line(1, Some(3), Some(1)), DropLine::Above);
        assert_eq!(selection.drop_line(3, Some(3), Some(4)), DropLine::Below);
        assert_eq!(selection.drop_line(0, Some(3), Some(2)), DropLine::None);
    }
}
