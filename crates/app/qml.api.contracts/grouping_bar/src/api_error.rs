use domain_grouping_bar_contracts::ChooseError;

/// Why the API could not carry out a call from QML.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    /// The id QML chose is not a tab of the bar.
    UnknownTab,
    /// The choice was applied, but the data layer could not save it.
    NotSaved(String),
}

impl From<ChooseError> for ApiError {
    fn from(error: ChooseError) -> Self {
        match error {
            ChooseError::UnknownTab => Self::UnknownTab,
        }
    }
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownTab => f.write_str("the grouping bar has no such tab"),
            Self::NotSaved(message) => write!(f, "the chosen source was not saved: {message}"),
        }
    }
}

impl std::error::Error for ApiError {}
