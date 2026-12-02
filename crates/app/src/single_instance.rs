//! One app per library: a second launch asks the running app to bring its
//! window forward, then quits.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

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
#[path = "tests/single_instance_test.rs"]
mod tests;
