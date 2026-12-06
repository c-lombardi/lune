//! What `Columns.qml` (the `Columns` singleton) shows for one column of the
//! main pane's track list.

/// A column as QML reads it: the keys of one object in `Columns.all`,
/// `Columns.hideable`, and `Columns.shown(...)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnView {
    /// `SortColumn::name`, which QML passes back to show or hide it.
    pub id: String,
    /// In the column heading.
    pub title: String,
    /// In menus, where a heading's short title wouldn't say enough.
    pub menu_title: String,
    pub align_right: bool,
    /// Shows the now-playing mark in place of its text.
    pub marks_playing: bool,
    /// Its text stands out from the others'.
    pub primary: bool,
    pub hideable: bool,
}
