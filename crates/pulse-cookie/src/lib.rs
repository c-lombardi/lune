//! The cookie PulseAudio clients authenticate with, created where libpulse
//! would when there is none. pulseaudio-rs, cpal's PulseAudio client, sends an
//! empty cookie instead, which pipewire-pulse refuses, so cpal falls back to
//! ALSA and lists every PCM. Drop this crate once pulseaudio-rs creates the
//! cookie itself (colinmarc/pulseaudio-rs#20).
#![cfg(target_os = "linux")]

use std::ffi::OsString;
use std::fs::{DirBuilder, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};

const COOKIE_LENGTH: usize = 256;

/// Call before cpal first connects to the sound server. Like libpulse, it
/// creates the cookie only when there is a server to connect to.
pub fn ensure() {
    let Some(path) = cookie_to_create(
        pulseaudio::socket_path_from_env(),
        pulseaudio::cookie_path_from_env(),
        std::env::var_os("PULSE_COOKIE"),
        std::env::home_dir(),
    ) else {
        return;
    };
    match create(&path) {
        Ok(true) => tracing::info!(path = %path.display(), "created the PulseAudio cookie"),
        Ok(false) => {}
        Err(err) => {
            tracing::warn!(path = %path.display(), %err, "could not create the PulseAudio cookie");
        }
    }
}

/// Where to create the cookie: nowhere without a server `socket` or with a
/// cookie already `found`, else `$PULSE_COOKIE`, else libpulse's default under
/// the home directory. The Flatpak sets `PULSE_COOKIE` to its own config
/// directory.
fn cookie_to_create(
    socket: Option<PathBuf>,
    found: Option<PathBuf>,
    pulse_cookie: Option<OsString>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    if socket.is_none() || found.is_some() {
        return None;
    }
    pulse_cookie
        .filter(|path| !path.is_empty())
        .map(PathBuf::from)
        .or_else(|| Some(home?.join(".config/pulse/cookie")))
}

/// Writes a random cookie unless something is already at `path`, and says
/// whether it did. The cookie is linked into place whole, so a client
/// starting at the same time never reads part of it.
fn create(path: &Path) -> io::Result<bool> {
    create_with(path, |draft, path| std::fs::hard_link(draft, path))
}

fn create_with(path: &Path, link: impl FnOnce(&Path, &Path) -> io::Result<()>) -> io::Result<bool> {
    let mut cookie = [0; COOKIE_LENGTH];
    File::open("/dev/urandom")?.read_exact(&mut cookie)?;
    if let Some(dir) = path.parent() {
        DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    }
    let mut draft = path.as_os_str().to_owned();
    draft.push(format!(".{}", std::process::id()));
    let draft = PathBuf::from(draft);
    write_new(&draft, &cookie).or_else(|err| {
        if err.kind() != io::ErrorKind::AlreadyExists {
            return Err(err);
        }
        // Left by an earlier process with this ID. Removing it rather than
        // opening it means a symlink planted there is never followed.
        remove(&draft)?;
        write_new(&draft, &cookie)
    })?;
    let linked = link(&draft, path);
    let _ = remove(&draft);
    match linked {
        Ok(()) => Ok(true),
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => Ok(false),
        // Some filesystems have no hard links: write in place, as libpulse does.
        Err(_) => match write_new(path, &cookie) {
            Ok(()) => Ok(true),
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => Ok(false),
            Err(err) => Err(err),
        },
    }
}

/// Writes `cookie` to a file it creates at `path`, readable only by the
/// user, and removes the file again if the write fails.
fn write_new(path: &Path, cookie: &[u8]) -> io::Result<()> {
    #[expect(
        clippy::disallowed_methods,
        reason = "the sound server's cookie, never a music file"
    )]
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(cookie).inspect_err(|_| {
        let _ = remove(path);
    })
}

fn remove(path: &Path) -> io::Result<()> {
    #[expect(
        clippy::disallowed_methods,
        reason = "the sound server's cookie or its draft, never a music file"
    )]
    std::fs::remove_file(path)
}

#[cfg(test)]
#[path = "tests/test_util.rs"]
mod test_util;

#[cfg(test)]
#[path = "tests/lib_test.rs"]
mod tests;
