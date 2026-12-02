//! The bridge to Qt for [`crate::api::window_layout`]: the properties, signals,
//! and methods QML sees.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use crate::api::window_layout::WindowLayoutRust;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
        include!("cxx-qt-lib/qlist.h");
        type QList_f64 = cxx_qt_lib::QList<f64>;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(i32, width, READ, NOTIFY)]
        #[qproperty(i32, height, READ, NOTIFY)]
        #[qproperty(bool, maximized, READ, CONSTANT)]
        #[qproperty(i32, filter_pane_width, cxx_name = "filterPaneWidth", READ, NOTIFY)]
        #[qproperty(i32, queue_pane_width, cxx_name = "queuePaneWidth", READ, NOTIFY)]
        #[qproperty(bool, queue_shown, cxx_name = "queueShown", READ, CONSTANT)]
        /// The main pane's hidden columns, by `SortColumn::name`.
        #[qproperty(QStringList, hidden_columns, cxx_name = "hiddenColumns", READ, NOTIFY)]
        #[qproperty(bool, album_grid, cxx_name = "albumGrid", READ, WRITE, NOTIFY)]
        type WindowLayout = super::WindowLayoutRust;
    }

    extern "RustQt" {
        /// Fits the saved layout to the screen (`WindowState::fitted`).
        #[qinvokable]
        fn fit(
            self: Pin<&mut WindowLayout>,
            available_width: i32,
            available_height: i32,
            main_pane_width: f64,
        );

        /// `width` and `height` are the size when not maximized.
        #[qinvokable]
        fn save(
            self: Pin<&mut WindowLayout>,
            width: f64,
            height: f64,
            maximized: bool,
            filter_pane_width: f64,
            queue_pane_width: f64,
            queue_shown: bool,
        );

        /// Shows or hides column `column` (a `SortColumn::name`).
        #[qinvokable]
        #[cxx_name = "setColumnShown"]
        fn set_column_shown(self: Pin<&mut WindowLayout>, column: &QString, shown: bool);

        /// `hidden` is passed in, though it is `hiddenColumns`, so a QML binding
        /// updates when it changes.
        #[qinvokable]
        #[cxx_name = "columnWidths"]
        fn column_widths(self: &WindowLayout, available: f64, hidden: &QStringList) -> QList_f64;
    }
}
