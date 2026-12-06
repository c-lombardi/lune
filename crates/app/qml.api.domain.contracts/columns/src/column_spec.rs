use lune_core::SortColumn;

/// One column of the main pane, as the domain defines it.
#[derive(Debug, Clone, Copy)]
pub struct ColumnSpec {
    /// The field the column sorts by.
    pub column: SortColumn,
    /// The heading QML shows.
    pub title: &'static str,
    /// The heading menus show, where the short one wouldn't say enough.
    pub menu_title: Option<&'static str>,
    pub align_right: bool,
    /// Shows the now-playing mark in place of its text.
    pub marks_playing: bool,
    /// Its text stands out from the others'.
    pub primary: bool,
    /// The width the row gives it, before it shrinks.
    pub width: f64,
    /// The most of the row it takes, when that is less than `width`.
    pub max_share: Option<f64>,
    /// Whether the user may hide it.
    pub hideable: bool,
}

impl ColumnSpec {
    /// The heading menus show.
    pub fn menu_title(&self) -> &'static str {
        self.menu_title.unwrap_or(self.title)
    }
}
