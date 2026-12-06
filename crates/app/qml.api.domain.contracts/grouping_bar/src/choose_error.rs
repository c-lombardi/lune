/// Why a tab id could not be chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChooseError {
    /// No tab of the bar has that id.
    UnknownTab,
}

impl std::fmt::Display for ChooseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownTab => f.write_str("the grouping bar has no such tab"),
        }
    }
}

impl std::error::Error for ChooseError {}
