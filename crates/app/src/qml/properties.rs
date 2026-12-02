//! The bridge to Qt for [`crate::models::properties`]: the properties, signals,
//! and methods QML sees.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use crate::models::properties::PropertiesModelRust;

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
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element = "TrackProperties"]
        #[qml_singleton]
        #[base = QAbstractListModel]
        /// The file name of the track shown.
        #[qproperty(QString, title, READ, NOTIFY)]
        #[qproperty(bool, loading, READ, NOTIFY)]
        /// The rows are the track's: Copy as JSON has something to copy.
        #[qproperty(bool, found, READ, NOTIFY)]
        /// Show in Folder has a file to show: the track is still there.
        #[qproperty(bool, revealable, READ, NOTIFY)]
        /// Why there are no rows, or empty.
        #[qproperty(QString, message, READ, NOTIFY)]
        type PropertiesModel = super::PropertiesModelRust;
    }

    unsafe extern "RustQt" {
        /// Loads track `track_id`, and asks for the dialog with `shown`.
        #[qinvokable]
        fn show(self: Pin<&mut PropertiesModel>, track_id: i64);

        /// What Ctrl+I shows: the first track selected in the pane
        /// selected in last, by each pane's `TrackSelection.selectedAt`
        /// (0 for a hidden pane). A track id of -1 is a track no longer in
        /// the library.
        #[qinvokable]
        #[cxx_name = "showSelected"]
        fn show_selected(
            self: Pin<&mut PropertiesModel>,
            view_track_id: i64,
            view_selected_at: i64,
            queue_track_id: i64,
            queue_selected_at: i64,
        );

        #[qinvokable]
        #[cxx_name = "copyJson"]
        fn copy_json(self: &PropertiesModel);

        #[qinvokable]
        #[cxx_name = "showInFolder"]
        fn show_in_folder(self: &PropertiesModel);

        #[qsignal]
        fn shown(self: Pin<&mut PropertiesModel>);

        #[qinvokable]
        #[cxx_override]
        fn data(self: &PropertiesModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &PropertiesModel, parent: &QModelIndex) -> i32;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &PropertiesModel) -> QHash_i32_QByteArray;

        #[inherit]
        #[cxx_name = "beginResetModel"]
        fn begin_reset_model(self: Pin<&mut PropertiesModel>);

        #[inherit]
        #[cxx_name = "endResetModel"]
        fn end_reset_model(self: Pin<&mut PropertiesModel>);
    }

    impl cxx_qt::Threading for PropertiesModel {}
}
