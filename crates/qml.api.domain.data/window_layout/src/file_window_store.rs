use std::path::PathBuf;

use domain_data_window_layout_contracts::{StoreError, WindowStore};
use lune_core::WindowState;

/// Keeps the layout in the window-state file `lune-core` reads at startup.
#[derive(Debug, Clone)]
pub struct FileWindowStore {
    path: PathBuf,
}

impl FileWindowStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl WindowStore for FileWindowStore {
    fn save(&self, state: &WindowState) -> Result<(), StoreError> {
        state
            .save(&self.path)
            .map_err(|err| StoreError::Io(err.to_string()))
    }
}

#[cfg(test)]
mod tests {
    #![expect(clippy::disallowed_methods, reason = "test fixtures in a temp dir")]

    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn store() -> (FileWindowStore, PathBuf) {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("lune-window-{}-{unique}", std::process::id()));
        let path = dir.join("window");
        (FileWindowStore::new(&path), dir)
    }

    #[test]
    fn a_saved_state_loads_back() {
        let (store, dir) = store();
        let state = WindowState {
            width: 900,
            height: 700,
            ..WindowState::default()
        };
        store.save(&state).unwrap();
        assert_eq!(WindowState::load(&dir.join("window")).unwrap(), state);
        let _ = std::fs::remove_dir_all(dir);
    }
}
