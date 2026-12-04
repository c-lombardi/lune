//! The bridge to Qt for [`crate::logging`]: the C++ it calls.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qtlogging.h");
        type QMessageLogContext<'a> = cxx_qt_lib::QMessageLogContext<'a>;
        type QtMsgType = cxx_qt_lib::QtMsgType;

        include!("lune-app/src/logging.h");
        #[namespace = "lune"]
        #[cxx_name = "installQtMessageHandler"]
        fn install_qt_message_handler(
            forward: fn(msg_type: QtMsgType, context: &QMessageLogContext, message: &QString),
        );
    }
}
