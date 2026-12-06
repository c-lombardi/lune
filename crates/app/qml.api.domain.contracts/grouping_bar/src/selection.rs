use crate::{Grouping, TabKind};

/// What the bar has chosen: the source the main pane shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Selection {
    pub kind: TabKind,
    /// The grouping, when `kind` is [`TabKind::Grouping`].
    pub grouping: Option<Grouping>,
}

impl Selection {
    /// The source id QML chose it by.
    pub const fn id(&self) -> &'static str {
        match self.grouping {
            Some(grouping) => grouping.name(),
            None => "playlists",
        }
    }
}
