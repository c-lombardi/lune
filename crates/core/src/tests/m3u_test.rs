use proptest::prelude::*;

use super::*;
use crate::test_util::TempDir;

fn entry(path: &Path) -> Entry<'_> {
    Entry {
        path,
        duration_ms: Some(1000),
        artist: Some("A"),
        title: "T",
    }
}

#[test]
fn a_playlist_is_written_as_extended_m3u8() {
    let paths = [
        PathBuf::from("/music/a.flac"),
        PathBuf::from("/music/b.mp3"),
    ];
    let entries = [
        Entry {
            path: &paths[0],
            duration_ms: Some(245_499),
            artist: Some("Radiohead"),
            title: "Paranoid Android",
        },
        Entry {
            path: &paths[1],
            duration_ms: None,
            artist: None,
            title: "Two\nlines",
        },
    ];
    assert_eq!(
        format(entries),
        (
            "#EXTM3U\n\
             #EXTINF:245,Radiohead - Paranoid Android\n/music/a.flac\n\
             #EXTINF:-1,Two lines\n/music/b.mp3\n"
                .to_owned(),
            0
        )
    );
}

#[test]
fn a_path_no_m3u8_can_hold_is_left_out_and_counted() {
    let broken = PathBuf::from("/music/one\nfile.flac");
    let spaced = PathBuf::from("/music/ends with a space ");
    let fine = PathBuf::from("/music/fine.flac");
    let (text, skipped) = format([entry(&broken), entry(&spaced), entry(&fine)]);
    assert_eq!(skipped, 2);
    assert_eq!(parse(text.as_bytes(), Path::new("/")), [fine]);
}

#[test]
fn messy_files_from_other_players_are_read() {
    let dir = Path::new("/lists");
    let cases: [(&[u8], &[&str]); 10] = [
        (b"", &[]),
        (b"#EXTM3U\n#EXTINF:1,x\n\n   \n#comment\n", &[]),
        (b"/m/a.flac\r\n/m/b.flac", &["/m/a.flac", "/m/b.flac"]),
        (b"\xEF\xBB\xBF/m/a.flac\n", &["/m/a.flac"]),
        (b"  /m/a.flac  \n", &["/m/a.flac"]),
        (
            b"sub/a.flac\n../b.flac\n",
            &["/lists/sub/a.flac", "/lists/../b.flac"],
        ),
        (b"/m/caf\xE9.mp3\n", &["/m/caf\u{e9}.mp3"]),
        // A stray Latin-1 byte on one line leaves the UTF-8 of the others alone.
        (
            b"/m/caf\xC3\xA9.flac\n/m/na\xEFve.flac\n",
            &["/m/caf\u{e9}.flac", "/m/na\u{ef}ve.flac"],
        ),
        (
            b"file:///m/a%20b.flac\nfile://localhost/m/c.flac\n",
            &["/m/a b.flac", "/m/c.flac"],
        ),
        // Another host, and an escape that isn't UTF-8.
        (b"file://server/m/a.flac\nfile:///m/%FF.flac\n", &[]),
    ];
    for (bytes, expected) in cases {
        let expected: Vec<PathBuf> = expected.iter().map(PathBuf::from).collect();
        assert_eq!(
            parse(bytes, dir),
            expected,
            "{:?}",
            String::from_utf8_lossy(bytes)
        );
    }
}

#[test]
fn a_percent_that_is_not_an_escape_is_kept() {
    assert_eq!(
        parse(b"file:///m/100%.flac\nfile:///m/%+1.flac\n", Path::new("/")),
        [PathBuf::from("/m/100%.flac"), PathBuf::from("/m/%+1.flac")]
    );
}

#[test]
fn only_a_playlist_file_name_is_written() {
    let dir = TempDir::new();
    let song = dir.path().join("song.flac");
    dir.touch("song.flac");
    let path = dir.path().join("a.flac");
    assert!(matches!(
        export(&song, [entry(&path)]),
        Err(CoreError::NotAPlaylistFile(_))
    ));
    assert_eq!(std::fs::read(&song).unwrap(), b"", "the file is untouched");
    assert!(matches!(
        export(&dir.path().join("list"), [entry(&path)]),
        Err(CoreError::NotAPlaylistFile(_))
    ));
    for name in ["mix.m3u8", "MIX.M3U", "old.m3u"] {
        let target = dir.path().join(name);
        assert_eq!(export(&target, [entry(&path)]).unwrap(), 0);
        assert_eq!(read(&target).unwrap(), std::slice::from_ref(&path));
    }
}

#[test]
fn a_playlist_file_that_cannot_be_read_is_an_error() {
    let dir = TempDir::new();
    assert!(matches!(
        read(&dir.path().join("none.m3u8")),
        Err(CoreError::Io { .. })
    ));
}

proptest! {
    #[test]
    fn any_bytes_parse_without_panicking(bytes in prop::collection::vec(any::<u8>(), 0..200)) {
        let _ = parse(&bytes, Path::new("/lists"));
    }

    #[test]
    fn an_exported_playlist_reads_back_as_the_same_paths_in_order(
        // Few names, so lists repeat tracks; spaces, accents, and a '#'
        // inside a name must survive.
        picks in prop::collection::vec(0..5usize, 0..20),
        duration_ms in prop::option::of(any::<u64>()),
        title in "[a-z #\n]{0,8}",
    ) {
        let names = ["a.flac", "b c.mp3", "caf\u{e9}.m4a", "#1.flac", "x%20y.flac"];
        let paths: Vec<PathBuf> = picks.iter().map(|&i| PathBuf::from("/music").join(names[i])).collect();
        let entries = paths.iter().map(|path| Entry { path, duration_ms, artist: None, title: &title });
        let (text, skipped) = format(entries);
        prop_assert_eq!(skipped, 0);
        prop_assert_eq!(parse(text.as_bytes(), Path::new("/elsewhere")), paths);
    }
}
