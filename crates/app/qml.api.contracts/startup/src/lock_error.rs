use std::fmt;

/// Why the library couldn't be taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LockError {
    /// Another instance is running on this library.
    InUse,
    /// The lock itself failed, for instance because the file can't be made.
    Failed(String),
}

impl fmt::Display for LockError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InUse => f.write_str("the library is already open"),
            Self::Failed(msg) => write!(f, "couldn't lock the library: {msg}"),
        }
    }
}

impl std::error::Error for LockError {}
