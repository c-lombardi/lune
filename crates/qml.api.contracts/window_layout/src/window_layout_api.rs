use crate::{WindowLayoutView, WindowSizes};

/// The window layout's API: what QML restores, sizes, and saves.
pub trait WindowLayoutApi: Send + Sync {
    /// The layout the app restored, as QML reads it.
    fn view(&self) -> WindowLayoutView;

    /// The restored layout fitted to the space the screen gives it.
    fn fit(
        &self,
        available_width: u32,
        available_height: u32,
        main_pane_width: f64,
    ) -> WindowLayoutView;

    /// Keeps the layout QML leaves, with the session state it is saved with.
    fn save(&self, window: WindowSizes) -> Result<(), String>;

    /// Shows or hides `column` (a `SortColumn::name`): the hidden names when
    /// that changed something, `None` when it did not.
    fn set_column_shown(&self, column: &str, shown: bool) -> Option<Vec<String>>;

    /// The width of each shown column, in pixels, for a row of `available`.
    fn column_widths(&self, available: f64, hidden: &[String]) -> Vec<f64>;
}
