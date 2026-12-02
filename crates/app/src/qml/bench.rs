//! The bridge to Qt for [`crate::api::bench`]: the properties, signals, and
//! methods QML sees.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use crate::api::bench::BenchProbeRust;

#[cxx_qt::bridge]
pub mod qobject {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(bool, enabled)]
        type BenchProbe = super::BenchProbeRust;
    }

    extern "RustQt" {
        #[qinvokable]
        #[cxx_name = "firstFrame"]
        fn first_frame(self: Pin<&mut BenchProbe>);

        /// The library's first view is shown; time to start scrolling.
        #[qsignal]
        #[cxx_name = "listFilled"]
        fn list_filled(self: Pin<&mut BenchProbe>);

        #[qinvokable]
        #[cxx_name = "beginPhase"]
        fn begin_phase(self: Pin<&mut BenchProbe>, name: &QString);

        /// One animation tick; `seconds` is the time since the previous one.
        #[qinvokable]
        fn frame(self: Pin<&mut BenchProbe>, seconds: f64);

        #[qinvokable]
        fn finish(self: Pin<&mut BenchProbe>, refresh_hz: f64);
    }

    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    impl cxx_qt::Threading for BenchProbe {}
    impl cxx_qt::Initialize for BenchProbe {}
}
