/// What a tab in the bar shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabKind {
    /// The library, grouped by one of its fields.
    Grouping,
    /// The playlists.
    Playlists,
}

impl TabKind {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Grouping => "grouping",
            Self::Playlists => "playlists",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "grouping" => Some(Self::Grouping),
            "playlists" => Some(Self::Playlists),
            _ => None,
        }
    }
}
