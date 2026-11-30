//! The system clipboard, for the bridges that copy text to it.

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

        include!("lune-app/src/clipboard.h");
        #[namespace = "lune"]
        #[cxx_name = "setClipboardText"]
        fn set_clipboard_text(text: &QString);
    }
}

pub fn set_text(text: &QString) {
    ffi::set_clipboard_text(text);
}
