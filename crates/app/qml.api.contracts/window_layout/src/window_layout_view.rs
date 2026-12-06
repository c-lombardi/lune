//! What `WindowLayout.qml` restores and saves: the window's size and its
//! panes.

/// The window as QML lays it out, in QML's units (`i32`, with the values
/// `lune-core`'s `WindowState` holds clamped to fit).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowLayoutView {
    pub width: i32,
    pub height: i32,
    pub maximized: bool,
    pub filter_pane_width: i32,
    pub queue_pane_width: i32,
    pub queue_shown: bool,
    /// The main pane's hidden columns, by `SortColumn::name`.
    pub hidden_columns: Vec<String>,
    pub album_grid: bool,
}
