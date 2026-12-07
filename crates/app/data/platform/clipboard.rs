use cxx_qt_lib::QString;

use crate::qml::clipboard::ffi;

pub fn set_text(text: &QString) {
    ffi::set_clipboard_text(text);
}
