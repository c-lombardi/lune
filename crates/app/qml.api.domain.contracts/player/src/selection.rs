use crate::Source;

/// The rows of one list QML named, in the order the list has them.
///
/// QML sends a selection as the rows it lays out, so a drag can name them in
/// any order, and a row dragged out of a list arrives as a negative index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Selection {
    pub source: Source,
    /// Ascending, without repeats.
    pub rows: Vec<usize>,
}

impl Selection {
    /// Leaves out negative rows, sorts what is left, and drops repeats.
    pub fn new(source: Source, rows: impl IntoIterator<Item = i32>) -> Self {
        let rows: std::collections::BTreeSet<usize> = rows
            .into_iter()
            .filter_map(|row| usize::try_from(row).ok())
            .collect();
        Self {
            source,
            rows: rows.into_iter().collect(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The first row, which is the one a play starts at.
    pub fn first(&self) -> Option<usize> {
        self.rows.first().copied()
    }
}
