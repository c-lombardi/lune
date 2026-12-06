use std::collections::BTreeSet;

/// The rows a track list has selected, and where a Shift-click range starts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selection {
    selected: BTreeSet<usize>,
    anchor: Option<usize>,
}

impl Selection {
    /// A selection of `selected` rows, with `anchor` where a Shift-click range
    /// starts.
    pub fn new(selected: BTreeSet<usize>, anchor: Option<usize>) -> Self {
        Self { selected, anchor }
    }

    /// Whether `row` is selected.
    pub fn contains(&self, row: usize) -> bool {
        self.selected.contains(&row)
    }

    /// The selected rows, in order.
    pub fn rows(&self) -> impl Iterator<Item = usize> + '_ {
        self.selected.iter().copied()
    }

    /// How many rows are selected.
    pub fn len(&self) -> usize {
        self.selected.len()
    }

    /// Whether nothing is selected.
    pub fn is_empty(&self) -> bool {
        self.selected.is_empty()
    }

    /// Where a Shift-click range starts: the last row clicked without Shift.
    pub fn anchor(&self) -> Option<usize> {
        self.anchor
    }
}
