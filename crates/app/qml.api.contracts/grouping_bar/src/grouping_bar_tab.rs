use domain_grouping_bar_contracts::TabKind;

/// One tab of the bar, as QML shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupingBarTab {
    /// `"grouping"` or `"playlists"`; QML branches on it.
    pub kind: TabKind,
    /// The source id QML passes back to choose the tab.
    pub id: String,
    pub title: String,
    /// The tab whose source the main pane shows now.
    pub current: bool,
}
