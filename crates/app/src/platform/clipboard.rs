//! The system clipboard, for the bridges that copy text to it.

use cxx_qt_lib::QString;

use crate::qml::clipboard::ffi;

pub fn set_text(text: &QString) {
    ffi::set_clipboard_text(text);
}
