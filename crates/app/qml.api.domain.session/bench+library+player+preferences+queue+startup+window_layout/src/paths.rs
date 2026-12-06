use std::path::PathBuf;

/// What the session needs from the app's command-line configuration, given
/// once at startup so the session doesn't depend on the app crate.
#[derive(Debug, Clone, Default)]
pub struct Paths {
    pub window_state_path: PathBuf,
    pub bench: bool,
}
