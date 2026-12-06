use crate::{Grouping, TabKind};

/// One button in the GroupingBar, as the domain defines it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tab {
    pub kind: TabKind,
    /// The grouping, when `kind` is [`TabKind::Grouping`].
    pub grouping: Option<Grouping>,
    pub title: &'static str,
}

impl Tab {
    /// The source id QML chooses this tab by.
    pub const fn id(&self) -> &'static str {
        match self.grouping {
            Some(grouping) => grouping.name(),
            None => "playlists",
        }
    }
}
