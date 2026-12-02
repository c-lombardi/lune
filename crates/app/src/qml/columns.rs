//! The bridge to Qt for [`crate::api::columns`]: the properties, signals, and
//! methods QML sees.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use crate::api::columns::ColumnsRust;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstringlist.h");
        type QStringList = cxx_qt_lib::QStringList;
        include!("cxx-qt-lib/qlist.h");
        type QList_QVariant = cxx_qt_lib::QList<cxx_qt_lib::QVariant>;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        /// Every column as an entry: `{ id, title, menuTitle, alignRight,
        /// marksPlaying, primary, hideable }`, `id` being its
        /// `SortColumn::name`.
        #[qproperty(QList_QVariant, all, READ, CONSTANT)]
        #[qproperty(QList_QVariant, hideable, READ, CONSTANT)]
        /// Between two cells of a row.
        #[qproperty(f64, spacing, READ, CONSTANT)]
        type Columns = super::ColumnsRust;
    }

    extern "RustQt" {
        /// The columns not in `hidden` (`SortColumn::name`s), which are the
        /// ones `WindowLayout.columnWidths` sizes. Rows build only these, so
        /// a hidden column costs nothing per row.
        #[qinvokable]
        fn shown(self: &Columns, hidden: &QStringList) -> QList_QVariant;
    }
}
