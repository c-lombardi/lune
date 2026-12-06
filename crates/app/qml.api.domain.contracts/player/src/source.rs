/// Which track list QML names a row in.
///
/// `Player`'s methods take one of these as their `source` string: the main
/// pane's view, or the queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// The main pane's view.
    View,
    Queue,
}

impl Source {
    /// The name QML sends. Case-sensitive: it is a fixed set of strings, not
    /// user input.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "view" => Some(Self::View),
            "queue" => Some(Self::Queue),
            _ => None,
        }
    }

    /// The name QML sends for this source.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Queue => "queue",
        }
    }
}
