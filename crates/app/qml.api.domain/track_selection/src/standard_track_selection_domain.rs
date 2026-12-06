use std::collections::BTreeSet;

use domain_track_selection_contracts::{DropLine, Selection, TrackSelectionDomain};

/// The rules track lists have always had: a click selects, Shift extends from
/// the last plain click, and Ctrl toggles.
#[derive(Debug, Clone, Copy, Default)]
pub struct StandardTrackSelectionDomain;

impl TrackSelectionDomain for StandardTrackSelectionDomain {
    fn click(&self, selection: &Selection, row: usize, extend: bool, toggle: bool) -> Selection {
        match (extend, selection.anchor()) {
            (true, Some(anchor)) => {
                let mut selected = if toggle {
                    selection.rows().collect::<BTreeSet<_>>()
                } else {
                    BTreeSet::new()
                };
                selected.extend(anchor.min(row)..=anchor.max(row));
                Selection::new(selected, Some(anchor))
            }
            _ if toggle => {
                let mut selected: BTreeSet<usize> = selection.rows().collect();
                if !selected.remove(&row) {
                    selected.insert(row);
                }
                Selection::new(selected, Some(row))
            }
            _ => self.select_range(selection, row, 1),
        }
    }

    fn keep(&self, selection: &Selection, row: usize) -> Selection {
        if selection.contains(row) {
            selection.clone()
        } else {
            self.select_range(selection, row, 1)
        }
    }

    fn select_range(&self, _selection: &Selection, start: usize, count: usize) -> Selection {
        Selection::new((start..start.saturating_add(count)).collect(), Some(start))
    }

    fn dragged(&self, selection: &Selection, row: usize) -> Vec<usize> {
        if selection.contains(row) {
            selection.rows().collect()
        } else {
            vec![row]
        }
    }

    fn drop_line(&self, row: usize, last_row: Option<usize>, drop_row: Option<usize>) -> DropLine {
        match drop_row {
            Some(drop) if drop == row => DropLine::Above,
            Some(drop) if Some(row) == last_row && drop == row + 1 => DropLine::Below,
            _ => DropLine::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    #[derive(Debug, Clone)]
    enum Op {
        Click {
            row: usize,
            extend: bool,
            toggle: bool,
        },
        Keep(usize),
        Range(usize, usize),
        Clear,
    }

    fn arb_op() -> impl Strategy<Value = Op> {
        prop_oneof![
            4 => (0..12usize, any::<bool>(), any::<bool>())
                .prop_map(|(row, extend, toggle)| Op::Click { row, extend, toggle }),
            1 => (0..12usize).prop_map(Op::Keep),
            1 => (0..12usize, 0..5usize).prop_map(|(start, count)| Op::Range(start, count)),
            1 => Just(Op::Clear),
        ]
    }

    fn apply(selection: &Selection, op: &Op) -> Selection {
        match *op {
            Op::Click {
                row,
                extend,
                toggle,
            } => StandardTrackSelectionDomain.click(selection, row, extend, toggle),
            Op::Keep(row) => StandardTrackSelectionDomain.keep(selection, row),
            Op::Range(start, count) => {
                StandardTrackSelectionDomain.select_range(selection, start, count)
            }
            Op::Clear => Selection::default(),
        }
    }

    proptest! {
        #[test]
        fn each_click_changes_the_selection_as_file_managers_do(
            ops in prop::collection::vec(arb_op(), 0..30),
        ) {
            let mut selection = Selection::default();
            let mut anchor: Option<usize> = None;
            for op in &ops {
                let before: BTreeSet<usize> = selection.rows().collect();
                let range = |from: usize, to: usize| -> BTreeSet<usize> {
                    (from.min(to)..=from.max(to)).collect()
                };
                let expected: BTreeSet<usize> = match *op {
                    Op::Click { row, extend: true, toggle } if anchor.is_some() => {
                        let range = range(anchor.unwrap(), row);
                        if toggle { before.union(&range).copied().collect() } else { range }
                    }
                    Op::Click { row, toggle: true, .. } => {
                        anchor = Some(row);
                        before.symmetric_difference(&BTreeSet::from([row])).copied().collect()
                    }
                    Op::Click { row, .. } => {
                        anchor = Some(row);
                        BTreeSet::from([row])
                    }
                    Op::Keep(row) if before.contains(&row) => before.clone(),
                    Op::Keep(row) => {
                        anchor = Some(row);
                        BTreeSet::from([row])
                    }
                    Op::Range(start, count) => {
                        anchor = Some(start);
                        (start..start + count).collect()
                    }
                    Op::Clear => {
                        anchor = None;
                        BTreeSet::new()
                    }
                };
                selection = apply(&selection, op);
                prop_assert_eq!(selection.rows().collect::<BTreeSet<_>>(), expected.clone(), "{:?}", op);
                prop_assert_eq!(selection.len(), selection.rows().count());
                prop_assert_eq!(selection.anchor(), anchor);
                for row in 0..14 {
                    prop_assert_eq!(selection.contains(row), expected.contains(&row));
                    let dragged: Vec<usize> = if expected.contains(&row) {
                        expected.iter().copied().collect()
                    } else {
                        vec![row]
                    };
                    prop_assert_eq!(StandardTrackSelectionDomain.dragged(&selection, row), dragged);
                }
            }
        }
    }

    #[test]
    fn a_drop_shows_above_the_row_it_lands_before_or_below_the_last_for_the_end() {
        let rows = [None, Some(0), Some(1), Some(2), Some(3), Some(4)];
        for last_row in rows {
            for drop_row in rows {
                for row in 0..4 {
                    let expected = if drop_row == Some(row) {
                        DropLine::Above
                    } else if last_row == Some(row) && drop_row == Some(row + 1) {
                        DropLine::Below
                    } else {
                        DropLine::None
                    };
                    assert_eq!(
                        StandardTrackSelectionDomain.drop_line(row, last_row, drop_row),
                        expected,
                        "{row} {last_row:?} {drop_row:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn keeping_a_selected_row_changes_nothing() {
        let selection = Selection::new(BTreeSet::from([3, 4]), Some(3));
        assert_eq!(StandardTrackSelectionDomain.keep(&selection, 4), selection);
    }
}
