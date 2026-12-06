use lune_core::SortColumn;

/// The window as QML lays it out: sizes in pixels, and the main pane's hidden
/// columns as the fields they hide.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutView {
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
    pub filter_pane_width: u32,
    pub queue_pane_width: u32,
    pub queue_shown: bool,
    pub hidden_columns: Vec<SortColumn>,
    pub album_grid: bool,
}
