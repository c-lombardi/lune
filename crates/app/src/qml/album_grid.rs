//! The bridge to Qt for [`crate::models::album_grid`]: the properties, signals,
//! and methods QML sees.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use crate::models::album_grid::AlbumGridModelRust;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtCore/QAbstractListModel>);
        type QAbstractListModel = crate::qml::list_model::qobject::QAbstractListModel;

        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QAbstractListModel]
        #[qproperty(i32, columns, READ, WRITE = set_columns, NOTIFY)]
        /// Off while the grid is hidden, so it holds no albums and skips
        /// reloading on every view change.
        #[qproperty(bool, active, READ, WRITE = set_active, NOTIFY)]
        /// The album whose tracks show between two rows, or -1. It closes
        /// when the grid is reset or the album leaves the view.
        #[qproperty(i64, open_album_id, cxx_name = "openAlbumId", READ, NOTIFY)]
        type AlbumGridModel = super::AlbumGridModelRust;
    }

    unsafe extern "RustQt" {
        /// Reloaded from `session::view`, or relaid for new `columns`.
        /// `reset` is false when the grid should keep its place. `columns`
        /// still has its old value at `modelAboutToBeReset`.
        #[qsignal]
        fn refreshed(self: Pin<&mut AlbumGridModel>, reset: bool);

        fn set_columns(self: Pin<&mut AlbumGridModel>, columns: i32);

        fn set_active(self: Pin<&mut AlbumGridModel>, active: bool);

        /// Opens album `album_id`, or closes it if it is open.
        #[qinvokable]
        #[cxx_name = "toggleAlbum"]
        fn toggle_album(self: Pin<&mut AlbumGridModel>, album_id: i64);

        #[qinvokable]
        #[cxx_name = "closeAlbum"]
        fn close_album(self: Pin<&mut AlbumGridModel>);

        /// The row that now holds the first album of row `row` of a grid
        /// that was `columns` wide.
        #[qinvokable]
        #[cxx_name = "relaidRow"]
        fn relaid_row(self: &AlbumGridModel, row: i32, columns: i32) -> i32;

        #[qinvokable]
        #[cxx_override]
        fn data(self: &AlbumGridModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &AlbumGridModel, parent: &QModelIndex) -> i32;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &AlbumGridModel) -> QHash_i32_QByteArray;

        #[inherit]
        #[cxx_name = "beginResetModel"]
        fn begin_reset_model(self: Pin<&mut AlbumGridModel>);

        #[inherit]
        #[cxx_name = "endResetModel"]
        fn end_reset_model(self: Pin<&mut AlbumGridModel>);
    }

    impl cxx_qt::Threading for AlbumGridModel {}
    impl cxx_qt::Initialize for AlbumGridModel {}
}
