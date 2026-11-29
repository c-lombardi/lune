use std::os::unix::fs::PermissionsExt;

use super::*;
use crate::test_util::TempDir;

fn mode(path: &Path) -> u32 {
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn a_cookie_is_made_only_for_a_server_without_one() {
    let socket = || Some(PathBuf::from("/run/user/1000/pulse/native"));
    let found = || Some(PathBuf::from("/home/someone/.config/pulse/cookie"));
    let home = || Some(PathBuf::from("/home/someone"));
    let flatpak = || Some(PathBuf::from("/var/config/pulse/cookie"));
    let default = || Some(PathBuf::from("/home/someone/.config/pulse/cookie"));
    for (socket, found, pulse_cookie, home, expected) in [
        (
            socket(),
            None,
            Some("/var/config/pulse/cookie"),
            home(),
            flatpak(),
        ),
        (
            socket(),
            None,
            Some("/var/config/pulse/cookie"),
            None,
            flatpak(),
        ),
        (socket(), None, Some(""), home(), default()),
        (socket(), None, None, home(), default()),
        (socket(), None, Some(""), None, None),
        (socket(), None, None, None, None),
        (socket(), found(), None, home(), None),
        (
            socket(),
            found(),
            Some("/var/config/pulse/cookie"),
            home(),
            None,
        ),
        (None, None, None, home(), None),
        (None, None, Some("/var/config/pulse/cookie"), home(), None),
    ] {
        assert_eq!(
            cookie_to_create(
                socket.clone(),
                found.clone(),
                pulse_cookie.map(OsString::from),
                home.clone()
            ),
            expected,
            "{socket:?} {found:?} {pulse_cookie:?} {home:?}"
        );
    }
}

#[test]
fn a_new_cookie_is_random_private_and_in_a_private_directory() {
    let temp = TempDir::new();
    let first = temp.path().join("one/pulse/cookie");
    let second = temp.path().join("two/pulse/cookie");

    assert!(create(&first).unwrap());
    assert!(create(&second).unwrap());

    let cookie = std::fs::read(&first).unwrap();
    assert_eq!(cookie.len(), COOKIE_LENGTH);
    assert_ne!(cookie, std::fs::read(&second).unwrap());
    assert_eq!(mode(&first), 0o600);
    assert_eq!(mode(first.parent().unwrap()), 0o700);
    assert_eq!(
        std::fs::read_dir(first.parent().unwrap()).unwrap().count(),
        1
    );
}

#[test]
fn an_existing_cookie_is_kept() {
    let temp = TempDir::new();
    let path = temp.path().join("cookie");
    #[expect(clippy::disallowed_methods, reason = "test fixture in a temp dir")]
    std::fs::write(&path, b"the server's").unwrap();

    assert!(!create(&path).unwrap());

    assert_eq!(std::fs::read(&path).unwrap(), b"the server's");
    assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 1);
}

#[test]
fn a_stale_draft_is_replaced_without_following_it() {
    let temp = TempDir::new();
    let path = temp.path().join("cookie");
    let other = temp.path().join("other");
    #[expect(clippy::disallowed_methods, reason = "test fixture in a temp dir")]
    std::fs::write(&other, b"someone else's").unwrap();
    let draft = temp.path().join(format!("cookie.{}", std::process::id()));
    std::os::unix::fs::symlink(&other, &draft).unwrap();

    assert!(create(&path).unwrap());

    assert_eq!(std::fs::read(&path).unwrap().len(), COOKIE_LENGTH);
    assert_eq!(std::fs::read(&other).unwrap(), b"someone else's");
    assert!(std::fs::symlink_metadata(&draft).is_err());
}

#[test]
fn without_hard_links_the_cookie_is_written_in_place() {
    let temp = TempDir::new();
    let path = temp.path().join("pulse/cookie");
    let unsupported = |_: &Path, _: &Path| Err(io::ErrorKind::Unsupported.into());

    assert!(create_with(&path, unsupported).unwrap());
    let cookie = std::fs::read(&path).unwrap();
    assert!(!create_with(&path, unsupported).unwrap());

    assert_eq!(cookie.len(), COOKIE_LENGTH);
    assert_eq!(std::fs::read(&path).unwrap(), cookie);
    assert_eq!(mode(&path), 0o600);
    assert_eq!(
        std::fs::read_dir(path.parent().unwrap()).unwrap().count(),
        1
    );
}

#[test]
fn a_cookie_that_cant_be_written_is_an_error() {
    let temp = TempDir::new();
    let file = temp.path().join("file");
    #[expect(clippy::disallowed_methods, reason = "test fixture in a temp dir")]
    std::fs::write(&file, b"").unwrap();

    assert!(create(&file.join("pulse/cookie")).is_err());
}

/// `ensure` asks the `pulseaudio` crate where the cookie is, so it has to be
/// the one cpal connects with: two versions could look in different places.
#[test]
fn cpal_and_this_crate_share_one_pulseaudio() {
    let lock =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../Cargo.lock")).unwrap();
    let pulseaudio = lock.matches("\nname = \"pulseaudio\"\n").count();
    assert_eq!(
        pulseaudio, 1,
        "Cargo.lock has {pulseaudio} versions of pulseaudio"
    );
    let cpal = lock
        .split("\n\n")
        .find(|package| package.contains("\nname = \"cpal\"\n"))
        .unwrap();
    assert!(
        cpal.contains("\n \"pulseaudio\",\n"),
        "cpal no longer uses pulseaudio:\n{cpal}"
    );
}
