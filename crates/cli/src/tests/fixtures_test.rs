use lune_core::{Library, ScanMode, is_audio_path, read_track_meta};

use super::*;
use crate::test_util::TempDir;

#[test]
fn the_fixtures_are_tagged_playable_audio() {
    let temp = TempDir::new();
    let folder = temp.path().join("fixtures");
    assert_eq!(write(&folder).unwrap(), TRACK_COUNT);

    let files: Vec<_> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(files.len(), TRACK_COUNT);

    let first = folder.join("01 Glass Wing.wav");
    assert!(is_audio_path(&first));
    let meta = read_track_meta(&first).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Glass Wing"));
    assert_eq!(meta.artist.as_deref(), Some("Kestrel"));
    assert_eq!(meta.album.as_deref(), Some("Migration"));
    assert_eq!(meta.track_no, Some(1));
    assert_eq!(meta.year, Some(2019));
    assert_eq!(meta.codec, "wav");
    assert!(
        (1_900..=2_100).contains(&meta.duration_ms),
        "{:?}",
        meta.duration_ms
    );
}

#[test]
fn a_scan_of_the_fixtures_is_a_library() {
    let temp = TempDir::new();
    let folder = temp.path().join("fixtures");
    assert_eq!(write(&folder).unwrap(), TRACK_COUNT);

    let mut library = Library::open(&temp.path().join("library.sqlite3")).unwrap();
    library.scan(&folder, ScanMode::Thorough, |_| {}).unwrap();
    let stats = library.stats().unwrap();
    assert_eq!(stats.tracks, TRACK_COUNT as u64);
    assert_eq!(stats.albums, 3);
    assert!(library.missing_tracks().unwrap().is_empty());
}
