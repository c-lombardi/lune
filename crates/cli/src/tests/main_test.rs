use clap::CommandFactory;

use super::*;

fn cli(words: &[&str]) -> Result<Cli, clap::Error> {
    Cli::try_parse_from(std::iter::once("lune-cli").chain(words.iter().copied()))
}

#[test]
fn the_command_definition_is_valid() {
    Cli::command().debug_assert();
}

#[test]
fn gen_library_takes_a_db_and_a_track_count_in_either_order() {
    for words in [
        &["gen-library", "bench.db", "--tracks", "100000"][..],
        &["gen-library", "--tracks=100000", "bench.db"],
    ] {
        let Command::GenLibrary { db, tracks } = cli(words).unwrap().command else {
            panic!("not gen-library");
        };
        assert_eq!((db, tracks), (PathBuf::from("bench.db"), 100_000));
    }
}

#[test]
fn gen_audio_takes_a_folder_a_db_and_a_settings_file() {
    let command = cli(&[
        "gen-audio",
        "fixtures",
        "--db",
        "library.db",
        "--settings",
        "settings.toml",
    ])
    .unwrap()
    .command;
    let Command::GenAudio {
        folder,
        db,
        settings,
    } = command
    else {
        panic!("not gen-audio");
    };
    assert_eq!(folder, PathBuf::from("fixtures"));
    assert_eq!(db, PathBuf::from("library.db"));
    assert_eq!(settings, PathBuf::from("settings.toml"));
}

#[test]
fn missing_or_malformed_arguments_are_errors() {
    for words in [
        &[][..],
        &["bogus"],
        &["gen-library", "bench.db"],
        &["gen-library", "--tracks", "many", "bench.db"],
        &["gen-audio", "fixtures", "--db", "library.db"],
    ] {
        assert!(cli(words).is_err(), "{words:?}");
    }
}

#[cfg(feature = "synthetic")]
#[test]
fn gen_audio_writes_fixtures_a_scanned_library_and_settings() {
    let temp = crate::test_util::TempDir::new();
    let folder = temp.path().join("fixtures");
    let db = temp.path().join("library.sqlite3");
    let settings = temp.path().join("settings.toml");

    gen_audio(folder.clone(), db.clone(), settings.clone()).unwrap();

    let files = std::fs::read_dir(&folder).unwrap().count();
    assert_eq!(files, crate::fixtures::TRACK_COUNT);
    let library = lune_core::Library::open(&db).unwrap();
    assert_eq!(
        library.stats().unwrap().tracks,
        crate::fixtures::TRACK_COUNT as u64
    );
    let saved = lune_core::Settings::load(&settings).unwrap().unwrap();
    assert_eq!(
        saved.library_folders,
        vec![std::path::absolute(&folder).unwrap()]
    );
}

#[cfg(feature = "synthetic")]
#[test]
fn gen_library_fails_while_another_lune_has_the_library() {
    let temp = crate::test_util::TempDir::new();
    let db = temp.path().join("library.sqlite3");
    let _app = lune_core::lock_library(&db).unwrap();
    let err = gen_library(db.clone(), 3).unwrap_err();
    assert!(
        matches!(
            err.downcast_ref(),
            Some(lune_core::CoreError::LibraryInUse(_))
        ),
        "{err:?}"
    );
}
