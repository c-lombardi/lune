/// The window as QML leaves it, in QML's units: reals, which the rules turn
/// into the pixels and percentages the state stores.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindowSizes {
    /// The size when not maximized.
    pub width: f64,
    pub height: f64,
    pub maximized: bool,
    pub filter_pane_width: f64,
    pub queue_pane_width: f64,
    pub queue_shown: bool,
    pub album_grid: bool,
}
