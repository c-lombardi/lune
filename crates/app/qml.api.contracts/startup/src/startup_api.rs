use crate::{Outcome, StartupError, StartupPaths};

/// One launch, from taking the library to Qt's exit code.
pub trait StartupApi {
    fn run(&mut self, paths: &StartupPaths) -> Result<Outcome, StartupError>;
}
