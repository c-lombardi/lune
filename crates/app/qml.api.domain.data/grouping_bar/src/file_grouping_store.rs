use std::fs;
use std::io;
use std::path::PathBuf;

use domain_data_grouping_bar_contracts::{GroupingStore, StoreError};
use domain_grouping_bar_contracts::{Grouping, Selection, TabKind};

/// Keeps the chosen source as one line, `kind|id`, in a file.
#[derive(Debug, Clone)]
pub struct FileGroupingStore {
    path: PathBuf,
}

impl FileGroupingStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }
}

impl GroupingStore for FileGroupingStore {
    fn load(&self) -> Result<Option<Selection>, StoreError> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(err) => return Err(StoreError::Io(err.to_string())),
        };
        let line = text.trim();
        if line.is_empty() {
            return Ok(None);
        }
        parse(line).map(Some)
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the stored source is Lune's own config file, not a music file"
    )]
    fn save(&self, selection: &Selection) -> Result<(), StoreError> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).map_err(|err| StoreError::Io(err.to_string()))?;
        }
        let kind = selection.kind.name();
        let id = selection.id();
        fs::write(&self.path, format!("{kind}|{id}\n"))
            .map_err(|err| StoreError::Io(err.to_string()))
    }
}

fn parse(line: &str) -> Result<Selection, StoreError> {
    let (kind, id) = line
        .split_once('|')
        .ok_or_else(|| StoreError::Corrupt(line.to_owned()))?;
    let kind = TabKind::from_name(kind).ok_or_else(|| StoreError::Corrupt(line.to_owned()))?;
    let grouping = if kind == TabKind::Playlists {
        None
    } else {
        Some(Grouping::from_name(id).ok_or_else(|| StoreError::Corrupt(line.to_owned()))?)
    };
    Ok(Selection { kind, grouping })
}

#[cfg(test)]
mod tests {
    #![expect(clippy::disallowed_methods, reason = "test fixtures in a temp dir")]

    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn store() -> (FileGroupingStore, PathBuf) {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("lune-grouping-{}-{unique}", std::process::id()));
        let path = dir.join("source");
        (FileGroupingStore::new(&path), dir)
    }

    fn albums() -> Selection {
        Selection {
            kind: TabKind::Grouping,
            grouping: Some(Grouping::Album),
        }
    }

    #[test]
    fn nothing_stored_loads_nothing() {
        let (store, dir) = store();
        assert_eq!(store.load(), Ok(None));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn round_trips_a_selection() {
        let (store, dir) = store();
        store.save(&albums()).unwrap();
        assert_eq!(store.load(), Ok(Some(albums())));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn round_trips_the_playlists() {
        let (store, dir) = store();
        let playlists = Selection {
            kind: TabKind::Playlists,
            grouping: None,
        };
        store.save(&playlists).unwrap();
        assert_eq!(store.load(), Ok(Some(playlists)));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_stored_value_it_does_not_know_is_corrupt() {
        let (store, dir) = store();
        fs::create_dir_all(&dir).unwrap();
        fs::write(&store.path, "grouping|nope\n").unwrap();
        assert!(matches!(store.load(), Err(StoreError::Corrupt(_))));
        let _ = fs::remove_dir_all(dir);
    }
}
