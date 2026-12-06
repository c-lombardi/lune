use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Resolves a folder's links: [`std::fs::canonicalize`] outside tests.
pub type Resolve = Arc<dyn Fn(&Path) -> std::io::Result<PathBuf> + Send + Sync>;
