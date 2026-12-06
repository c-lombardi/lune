//! A temp directory for this crate's tests.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Each test gets a name no earlier one had: Windows can't create a
/// directory where a dropped one is still pending deletion.
static NEXT_TEMP_DIR: AtomicU64 = AtomicU64::new(0);

pub struct TempDir(PathBuf);

impl TempDir {
    pub fn new() -> Self {
        let mut n = 0u64;
        let path = loop {
            let path = std::env::temp_dir().join(format!(
                "lune-app-test-{}-{n}",
                NEXT_TEMP_DIR.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&path) {
                Ok(()) => break path,
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
                Err(err) => panic!("could not create {}: {err}", path.display()),
            }
        };
        // Canonical, like the paths the scanner stores.
        Self(std::fs::canonicalize(path).unwrap())
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        #[expect(clippy::disallowed_methods, reason = "removes the test's own temp dir")]
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
