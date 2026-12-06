use std::collections::BTreeSet;

use lune_core::{BrowseState, SortColumn, WindowState};

/// The layout state the app keeps: the state the last run saved, and the
/// session values a save takes with it.
pub trait WindowLayoutSession: Send + Sync {
    /// The layout the last run left, as the app restored it.
    fn saved(&self) -> WindowState;

    /// The main pane's hidden columns.
    fn hidden_columns(&self) -> BTreeSet<SortColumn>;

    /// Hides `hidden` and shows the rest.
    fn set_hidden_columns(&self, hidden: BTreeSet<SortColumn>);

    /// The player's volume and mute, which the state saves too.
    fn volume(&self) -> (f64, bool);

    /// Where the main pane is browsing.
    fn browse(&self) -> BrowseState;

    /// Whether this run is a benchmark, which never saves.
    fn bench(&self) -> bool;
}
