//! The bridge to Qt for [`crate::platform::color_scheme`]: the C++ it calls.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("lune-app/src/platform/color_scheme.h");
        #[namespace = "lune"]
        #[cxx_name = "forceColorScheme"]
        fn force_color_scheme(dark: bool, set_palette: bool);

        #[namespace = "lune"]
        #[cxx_name = "followSystemColorScheme"]
        fn follow_system_color_scheme(reset_palette: bool);
    }
}
