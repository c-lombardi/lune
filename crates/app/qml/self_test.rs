#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use crate::api::self_test::SelfTestRust;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        /// `--self-test`'s result: QML reports each check here, then finishes.
        #[qobject]
        #[qml_element = "SelfTest"]
        #[qml_singleton]
        #[qproperty(bool, enabled, READ, CONSTANT)]
        type SelfTest = super::SelfTestRust;

        /// Prints the check as it ran: `ok` or `FAIL`.
        #[qinvokable]
        fn check(self: Pin<&mut Self>, name: &QString, ok: bool, detail: &QString);

        /// Prints the summary and returns the code QML passes to `Qt.exit`:
        /// 0 when every check passed.
        #[qinvokable]
        fn finish(self: Pin<&mut Self>) -> i32;
    }

    impl cxx_qt::Threading for SelfTest {}
    impl cxx_qt::Initialize for SelfTest {}
}
