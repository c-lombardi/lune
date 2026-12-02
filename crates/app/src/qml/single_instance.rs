//! The bridge to Qt for [`crate::platform::single_instance`]: the C++ it calls.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("lune-app/src/platform/single_instance.h");
        #[namespace = "lune"]
        #[cxx_name = "sendToRunning"]
        fn send_to_running(name: &QString, token: &QString) -> bool;

        #[namespace = "lune"]
        fn listen(name: &QString) -> QString;
    }
}
