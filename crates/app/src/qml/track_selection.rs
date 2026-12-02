//! The bridge to Qt for [`crate::api::track_selection`]: the properties,
//! signals, and methods QML sees.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use crate::api::track_selection::TrackSelectionRust;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qlist.h");
        type QList_i32 = cxx_qt_lib::QList<i32>;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(i32, count, READ, NOTIFY)]
        /// Changes with every change to the selection.
        #[qproperty(i32, revision, READ, NOTIFY)]
        /// When rows were last selected, as a number that grows across
        /// every selection in the app; 0 while nothing is selected.
        #[qproperty(i64, selected_at, cxx_name = "selectedAt", READ, NOTIFY)]
        type TrackSelection = super::TrackSelectionRust;
    }

    unsafe extern "RustQt" {
        /// `extend` is Shift, `toggle` is Ctrl (Cmd on macOS).
        #[qinvokable]
        fn click(self: Pin<&mut TrackSelection>, row: i32, extend: bool, toggle: bool);

        /// Selects only `row`, unless it is already selected: what a
        /// right-click does before its menu acts on the selection.
        #[qinvokable]
        fn keep(self: Pin<&mut TrackSelection>, row: i32);

        #[qinvokable]
        #[cxx_name = "selectRange"]
        fn select_range(self: Pin<&mut TrackSelection>, start: i32, count: i32);

        #[qinvokable]
        fn clear(self: Pin<&mut TrackSelection>);

        #[qinvokable]
        fn contains(self: &TrackSelection, row: i32) -> bool;

        /// In ascending order.
        #[qinvokable]
        fn rows(self: &TrackSelection) -> QList_i32;

        /// What a drag of `row` moves, in ascending order: the selection if
        /// it holds `row`, else that row alone.
        #[qinvokable]
        fn dragged(self: &TrackSelection, row: i32) -> QList_i32;

        /// Where row `row` of a list whose last row is `last_row` shows the
        /// line for a drop before row `drop_row` (-1 for none): "above",
        /// "below", or "".
        #[qinvokable]
        #[cxx_name = "dropLine"]
        fn drop_line(self: &TrackSelection, row: i32, last_row: i32, drop_row: i32) -> QString;
    }
}
