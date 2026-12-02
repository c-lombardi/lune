//! One app per library: a second launch asks the running app to bring its
//! window forward, then quits.

use cxx_qt_lib::QString;

use crate::qml::single_instance::ffi;

/// Whether the app listening at `address` heard the request. `token` lets
/// it take focus on Wayland, where only the launched app may.
pub fn bring_running_forward(address: &str, token: &str) -> bool {
    ffi::send_to_running(&QString::from(address), &QString::from(token))
}

/// Takes requests from later launches at `address`.
pub fn listen(address: &str) {
    let error = ffi::listen(&QString::from(address));
    if error.is_empty() {
        tracing::debug!(%address, "listening for other launches");
    } else {
        tracing::warn!(%address, %error, "a second launch can't bring this window forward");
    }
}

#[cfg(test)]
#[path = "../tests/platform/single_instance_test.rs"]
mod tests;
