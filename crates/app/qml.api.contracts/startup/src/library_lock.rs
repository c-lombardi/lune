use std::any::Any;
use std::path::Path;

use crate::LockError;

/// Holds the library open for as long as the returned guard is alive.
pub trait LibraryLock {
    fn lock(&self, db_path: &Path) -> Result<Box<dyn Any>, LockError>;
}
