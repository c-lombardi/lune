//! The bridge to Qt for [`crate::models::albums`]: the properties, signals, and
//! methods QML sees.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use crate::models::albums::AlbumListModelRust;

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
        #[qproperty(i32, album_count, cxx_name = "albumCount", READ, NOTIFY)]
        #[qproperty(bool, one_album, cxx_name = "oneAlbum", READ, WRITE = set_one_album, NOTIFY)]
        /// With `oneAlbum`, the album shown; -1 shows none.
        #[qproperty(i64, album_id, cxx_name = "albumId", READ, WRITE = set_album_id, NOTIFY)]
        type AlbumListModel = super::AlbumListModelRust;
    }

    unsafe extern "RustQt" {
        /// Reloaded from `session::view`. `reset` is false when the list
        /// should keep its position (a rescan).
        #[qsignal]
        fn refreshed(self: Pin<&mut AlbumListModel>, reset: bool);

        fn set_one_album(self: Pin<&mut AlbumListModel>, one_album: bool);

        fn set_album_id(self: Pin<&mut AlbumListModel>, album_id: i64);

        #[qinvokable]
        #[cxx_override]
        fn data(self: &AlbumListModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &AlbumListModel, parent: &QModelIndex) -> i32;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &AlbumListModel) -> QHash_i32_QByteArray;

        #[inherit]
        #[cxx_name = "beginResetModel"]
        fn begin_reset_model(self: Pin<&mut AlbumListModel>);

        #[inherit]
        #[cxx_name = "endResetModel"]
        fn end_reset_model(self: Pin<&mut AlbumListModel>);

    }

    impl cxx_qt::Threading for AlbumListModel {}
    impl cxx_qt::Initialize for AlbumListModel {}
}
