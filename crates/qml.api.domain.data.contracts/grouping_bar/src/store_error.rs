/// Why a stored source could not be read or written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// The store could not be read or written.
    Io(String),
    /// What was stored isn't a selection this version knows.
    Corrupt(String),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(message) => write!(f, "the source could not be read or written: {message}"),
            Self::Corrupt(message) => write!(f, "the stored source is not understood: {message}"),
        }
    }
}

impl std::error::Error for StoreError {}
