//! One app per library: a second launch asks the running app to bring its
//! window forward, then quits.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use std::path::{Path, PathBuf};

use cxx_qt_lib::QString;

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("lune-app/src/single_instance.h");
        #[namespace = "lune"]
        #[cxx_name = "sendToRunning"]
        fn send_to_running(name: &QString, token: &QString) -> bool;

        #[namespace = "lune"]
        fn listen(name: &QString) -> QString;
    }
}

/// Whether the app running on this library heard the request.
pub fn bring_running_forward(db_path: &Path) -> bool {
    // Only the app the user launched may take focus on Wayland: this token,
    // from the launcher, passes that on to the running one.
    let token = std::env::var("XDG_ACTIVATION_TOKEN").unwrap_or_default();
    ffi::send_to_running(&server_name(db_path), &QString::from(&token))
}

/// Takes requests from later launches on this library.
pub fn listen(db_path: &Path) {
    let name = server_name(db_path);
    let error = ffi::listen(&name);
    if error.is_empty() {
        tracing::debug!(%name, "listening for other launches");
    } else {
        tracing::warn!(%name, %error, "a second launch can't bring this window forward");
    }
}

fn server_name(db_path: &Path) -> QString {
    let name = lune_core::instance_name(db_path);
    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let flatpak_id = std::env::var("FLATPAK_ID").ok();
    let path = socket_path(runtime_dir, flatpak_id.as_deref(), &name);
    path.as_deref()
        .and_then(Path::to_str)
        .map_or_else(|| QString::from(&name), QString::from)
}

/// Linux's per-user runtime folder rather than Qt's default, the shared
/// `/tmp`. Instances of one Flatpak each get their own `/tmp` and share only
/// the app's folder in it. Elsewhere Qt's default is already per user.
fn socket_path(
    runtime_dir: Option<PathBuf>,
    flatpak_id: Option<&str>,
    name: &str,
) -> Option<PathBuf> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let dir = runtime_dir.filter(|dir| dir.is_absolute())?;
    Some(match flatpak_id {
        Some(id) if !id.is_empty() => dir.join("app").join(id).join(name),
        _ => dir.join(name),
    })
}

#[cfg(test)]
#[path = "tests/single_instance_test.rs"]
mod tests;
