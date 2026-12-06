use super::*;

use std::sync::Arc;
use std::time::SystemTime;

use lune_core::{Library, ListId, Queue, QueueCursor, QueueSnapshot};

use crate::test_util::TempDir;

/// A session with an empty queue: these saves carry their own data, and none
/// of them can fail.
struct EmptySession;

impl SessionSaves for EmptySession {
    fn snapshot(&self) -> QueueSnapshot {
        Queue::default().snapshot()
    }

    fn cursor(&self) -> QueueCursor {
        Queue::default().cursor_state()
    }

    fn report(&self, message: &str) {
        panic!("a playlist or play save cannot fail: {message}");
    }
}

fn playlist(id: &str, track_ids: Vec<i64>) -> Playlist {
    Playlist {
        id: id.parse::<ListId>().unwrap(),
        name: format!("list {id}"),
        track_ids,
    }
}

/// A library with one track, and its id.
fn library_with_a_track(dir: &TempDir) -> (Library, i64) {
    dir.wav("music/1.wav");
    let mut library = Library::open(&dir.path().join("library.sqlite3")).unwrap();
    library
        .scan(
            &dir.path().join("music"),
            lune_core::ScanMode::Thorough,
            |_| {},
        )
        .unwrap();
    let id = library.track_list().unwrap()[0].id;
    (library, id)
}

#[test]
fn a_batch_of_saves_records_every_play_and_the_last_playlists() {
    let dir = TempDir::new();
    let (mut library, track) = library_with_a_track(&dir);
    let at = |secs| SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs);
    let mut saver = Saver::new(&library, Arc::new(EmptySession));
    saver.write(
        &mut library,
        &[
            Save::Playlists(vec![playlist("2", vec![track])]),
            Save::Play(track, at(10)),
            Save::Playlists(vec![playlist("3", vec![track, track])]),
            Save::Play(track, at(20)),
        ],
    );
    assert_eq!(
        library.playlists().unwrap(),
        [playlist("3", vec![track, track])]
    );
    assert_eq!(
        library.track_list().unwrap()[0].played_ns,
        Some(20_000_000_000)
    );

    // Saved against what is stored now, so dropping the last one deletes it.
    saver.write(&mut library, &[Save::Playlists(Vec::new())]);
    assert!(library.playlists().unwrap().is_empty());
}
