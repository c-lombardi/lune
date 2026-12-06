use std::collections::BTreeSet;

use lune_core::{SortColumn, WindowState};

use crate::LayoutView;

/// The window layout's rules: how a saved state lays out, how the columns
/// size and squeeze, and how QML's numbers become the state's.
pub trait WindowLayoutDomain: Send + Sync {
    /// `state` as QML lays it out.
    fn view(&self, state: &WindowState) -> LayoutView;

    /// `state` fitted to the space the screen gives it, as QML lays it out.
    fn fitted(
        &self,
        state: &WindowState,
        available_width: u32,
        available_height: u32,
        main_pane_width: u32,
    ) -> LayoutView;

    /// The width of each shown column, in pixels: hideable ones shrink, then
    /// drop from the right, before the title takes what the others leave.
    fn column_widths(&self, available: f64, hidden: &[String]) -> Vec<f64>;

    /// `hidden` with `column` shown or hidden, or `None` for a column that
    /// doesn't exist or a change that leaves it as it was.
    fn with_column_shown(
        &self,
        hidden: &BTreeSet<SortColumn>,
        column: &str,
        shown: bool,
    ) -> Option<BTreeSet<SortColumn>>;

    /// A QML size as whole pixels: the cast saturates, and NaN becomes 0.
    fn pixels(&self, value: f64) -> u32;

    /// A volume from 0.0 to 1.0 as a whole percentage, full for one that
    /// isn't a number.
    fn percent(&self, volume: f64) -> u32;
}
