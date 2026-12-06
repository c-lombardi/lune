use super::Command;
use std::fs::File;
use std::io;
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

use dbus::Message;
use dbus::arg::PropMap;
use dbus::blocking::Connection;
use dbus::message::MatchRule;

use player_preferences_startup_track_properties_uri as uri;

mod answer;
mod step;

use answer::Answer;
use step::Step;

pub fn first_that_works(steps: &[Step]) -> io::Result<()> {
    let mut last = io::Error::other("there is no way to show it");
    for (name, step) in steps {
        match step() {
            Ok(()) => return Ok(()),
            Err(err) => {
                tracing::debug!(%err, "{name} could not show the file");
                last = err;
            }
        }
    }
    Err(last)
}

/// Starting a file manager can take a while.
const TIMEOUT: Duration = Duration::from_secs(25);

/// The portal needs no Flatpak permission. It takes the file as a
/// descriptor, since a path in the sandbox may not be the host's.
pub fn open_directory(file: &File) -> io::Result<()> {
    let fd = OwnedFd::from(file.try_clone()?);
    let connection = Connection::new_session().map_err(io::Error::other)?;
    // Matched before the call, so the answer can't come before it.
    let (responses, received) = mpsc::channel();
    connection
        .add_match(
            MatchRule::new_signal("org.freedesktop.portal.Request", "Response"),
            move |(response,): (u32,), _: &Connection, message: &Message| {
                if let (Some(request), Some(sender)) = (message.path(), message.sender()) {
                    let _ = responses.send(Answer {
                        request: request.into_static(),
                        sender: sender.to_string(),
                        response,
                    });
                }
                true
            },
        )
        .map_err(io::Error::other)?;
    let deadline = Instant::now() + TIMEOUT;
    let call = connection
        .with_proxy(PORTAL, "/org/freedesktop/portal/desktop", TIMEOUT)
        .method_call::<(dbus::Path<'static>,), _, _, _>(
            "org.freedesktop.portal.OpenURI",
            "OpenDirectory",
            ("", fd, PropMap::new()),
        );
    let request = match call {
        Ok((request,)) => request,
        Err(err) => return asked(Err(err)),
    };
    // Any peer can send this connection a Response, so only the
    // portal's counts. It is running now: it took the call.
    let owner = connection
        .with_proxy("org.freedesktop.DBus", "/org/freedesktop/DBus", TIMEOUT)
        .method_call::<(String,), _, _, _>("org.freedesktop.DBus", "GetNameOwner", (PORTAL,));
    let portal = match owner {
        Ok((portal,)) => portal,
        Err(err) => {
            tracing::debug!(%err, "the portal took the call but has no owner to hear from");
            return Ok(());
        }
    };
    let wait = |left| connection.process(left).map(drop).map_err(io::Error::other);
    answered(response(&received, &request, &portal, deadline, wait)?)
}

const PORTAL: &str = "org.freedesktop.portal.Desktop";

/// The answer `portal` gives to `request`, or `None` if it gives none
/// by `deadline`. `wait` takes in messages for up to the time it is
/// given.
pub fn response(
    received: &Receiver<Answer>,
    request: &dbus::Path,
    portal: &str,
    deadline: Instant,
    mut wait: impl FnMut(Duration) -> io::Result<()>,
) -> io::Result<Option<u32>> {
    loop {
        let answer = received.try_iter().find_map(|answer| {
            (answer.request == *request && answer.sender == portal).then_some(answer.response)
        });
        if answer.is_some() {
            return Ok(answer);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        wait(left)?;
    }
}

/// Taking the call only means the portal will try, so the next way is tried
/// only if it answers that it failed: a dismissal (1) or no answer isn't one.
pub fn answered(response: Option<u32>) -> io::Result<()> {
    match response {
        None | Some(0 | 1) => Ok(()),
        Some(code) => Err(io::Error::other(format!(
            "the portal could not show it ({code})"
        ))),
    }
}

pub fn show_items(path: &Path) -> io::Result<()> {
    let connection = Connection::new_session().map_err(io::Error::other)?;
    asked(
        connection
            .with_proxy(
                "org.freedesktop.FileManager1",
                "/org/freedesktop/FileManager1",
                TIMEOUT,
            )
            .method_call::<(), _, _, _>(
                "org.freedesktop.FileManager1",
                "ShowItems",
                (vec![uri::file_uri(path.as_os_str().as_bytes())], ""),
            ),
    )
}

/// Opens the folder without selecting the file, for desktops with
/// neither D-Bus service.
pub fn open_folder(path: &Path) -> io::Result<()> {
    let folder = path
        .parent()
        .ok_or_else(|| io::Error::other("the file has no folder"))?;
    // Waited for, so it is reaped and its exit status says whether it
    // worked. Where xdg-open runs the file manager in the foreground
    // that lasts until its window closes, which holds only this thread.
    let status = Command::new("xdg-open").arg(folder).status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!("xdg-open {status}")))
    }
}

/// A call that timed out may still be carried out, so it counts as
/// asked: trying the next way could open a second window.
pub fn asked(call: Result<(), dbus::Error>) -> io::Result<()> {
    match call {
        Err(err) if err.name() == Some("org.freedesktop.DBus.Error.NoReply") => {
            tracing::debug!(%err, "no answer; it may still show the file");
            Ok(())
        }
        call => call.map_err(io::Error::other),
    }
}
