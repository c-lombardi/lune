use super::*;
use crate::test_util::TempDir;

fn send(name: &Path, token: &str) -> bool {
    ffi::send_to_running(
        &QString::from(name.to_str().unwrap()),
        &QString::from(token),
    )
}

#[test]
fn with_no_app_running_the_request_fails() {
    let dir = TempDir::new();
    assert!(!send(&dir.path().join("nobody"), ""));
}

#[cfg(target_os = "linux")]
#[test]
fn the_socket_is_in_the_runtime_folder_or_the_flatpak_folder_in_it() {
    let run = || Some(PathBuf::from("/run/user/1000"));
    for (runtime_dir, flatpak_id, expected) in [
        (run(), None, Some("/run/user/1000/lune-0")),
        (run(), Some(""), Some("/run/user/1000/lune-0")),
        (
            run(),
            Some("io.github.fritojay.Lune"),
            Some("/run/user/1000/app/io.github.fritojay.Lune/lune-0"),
        ),
        (None, None, None),
        (Some(PathBuf::from("relative")), None, None),
    ] {
        assert_eq!(
            socket_path(runtime_dir.clone(), flatpak_id, "lune-0"),
            expected.map(PathBuf::from),
            "{runtime_dir:?} {flatpak_id:?}"
        );
    }
}

#[cfg(unix)]
mod unix {
    use std::io::{Read, Write};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::time::{Duration, Instant};

    use super::*;

    /// What a running app on `listener` receives, answering with `reply`.
    fn answer(listener: UnixListener, reply: &'static [u8]) -> std::thread::JoinHandle<Vec<u8>> {
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut message = Vec::new();
            let mut byte = [0];
            while !message.ends_with(b"\n\n") && stream.read(&mut byte).unwrap() == 1 {
                message.push(byte[0]);
            }
            stream.write_all(reply).unwrap();
            message
        })
    }

    #[test]
    fn a_running_app_gets_the_request_and_the_launch_token() {
        let dir = TempDir::new();
        for (i, (token, expected)) in [
            ("", &b"raise\n\n"[..]),
            ("abc_123", b"raise\ntoken=abc_123\n\n"),
            ("two\nlines", b"raise\n\n"),
        ]
        .into_iter()
        .enumerate()
        {
            let name = dir.path().join(format!("lune-{i}"));
            let running = answer(UnixListener::bind(&name).unwrap(), b"ok\n");
            assert!(send(&name, token), "{token:?}");
            assert_eq!(running.join().unwrap(), expected, "{token:?}");
        }
    }

    #[test]
    fn an_app_that_accepts_but_never_answers_counts_as_not_running() {
        let dir = TempDir::new();
        let name = dir.path().join("lune");
        let _hung = UnixListener::bind(&name).unwrap();
        let started = Instant::now();
        assert!(!send(&name, ""));
        assert!(started.elapsed() < Duration::from_secs(3));
    }

    #[test]
    fn a_wrong_answer_counts_as_not_running() {
        let dir = TempDir::new();
        let name = dir.path().join("lune");
        let other = answer(UnixListener::bind(&name).unwrap(), b"no\n");
        assert!(!send(&name, ""));
        other.join().unwrap();
    }

    #[test]
    fn a_socket_left_by_a_crash_is_replaced() {
        let dir = TempDir::new();
        let name = dir.path().join("lune");
        drop(UnixListener::bind(&name).unwrap());
        assert!(name.exists());
        let error = ffi::listen(&QString::from(name.to_str().unwrap()));
        assert!(error.is_empty(), "{error}");
        UnixStream::connect(&name).unwrap();
    }
}
