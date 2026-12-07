use std::fmt;

use crate::LockError;

/// Why a launch failed.
#[derive(Debug)]
pub enum StartupError {
    Lock(LockError),
    Wiring(String),
    Ui(String),
    /// Qt's event loop exited with this code.
    EventLoop(i32),
}

impl fmt::Display for StartupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lock(err) => write!(f, "{err}"),
            Self::Wiring(msg) => write!(f, "couldn't wire the app: {msg}"),
            Self::Ui(msg) => write!(f, "couldn't start the window: {msg}"),
            Self::EventLoop(code) => write!(f, "Qt event loop exited with code {code}"),
        }
    }
}

impl std::error::Error for StartupError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Lock(err) => Some(err),
            Self::Wiring(_) | Self::Ui(_) | Self::EventLoop(_) => None,
        }
    }
}
