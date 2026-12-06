use std::collections::BTreeSet;

use lune_core::SortColumn;

use crate::ColumnSpec;

/// The main pane's columns: which exist, in display order, and what a hidden
/// set leaves showing.
pub trait ColumnsDomain: Send + Sync {
    /// Every column, in display order.
    fn columns(&self) -> &'static [ColumnSpec];

    /// The space between columns, in pixels.
    fn spacing(&self) -> f64;

    /// The columns `hidden` leaves showing, in display order.
    fn shown(&self, hidden: &BTreeSet<SortColumn>) -> Vec<&'static ColumnSpec>;

    /// The columns QML named; names the domain does not know are left out.
    fn named(&self, names: &[String]) -> BTreeSet<SortColumn>;
}
