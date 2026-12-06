use crate::StartupPaths;

/// The app-side wiring startup does before Qt exists.
pub trait Preparation {
    /// Opens the session the views share: the saved queue and cursor.
    fn open_session(&self, paths: &StartupPaths);
    /// Makes `config` the one the app reads and builds the composition roots
    /// QML does not create.
    fn compose_apis(&self) -> Result<(), String>;
    /// Platform setup that needs no window.
    fn prepare_platform(&self);
}
