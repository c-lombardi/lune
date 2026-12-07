//! Whether the app is light or dark: the system's choice, or the user's.

use app_core::ColorScheme;

use crate::transport::contract::color_scheme::ffi;

/// Qt asks the platform for the scheme, which macOS and Windows follow, but
/// KDE's platform theme ignores the request (KDE bug 509488), so on Linux the
/// palette is set too.
const SET_PALETTE: bool = cfg!(target_os = "linux");

/// Call once QML has loaded: Qt Quick doesn't take an application palette
/// set before it.
pub fn apply(scheme: ColorScheme) {
    match scheme {
        ColorScheme::System => ffi::follow_system_color_scheme(SET_PALETTE),
        ColorScheme::Light => ffi::force_color_scheme(false, SET_PALETTE),
        ColorScheme::Dark => ffi::force_color_scheme(true, SET_PALETTE),
    }
}
