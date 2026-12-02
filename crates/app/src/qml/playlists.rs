//! The bridge to Qt for [`crate::models::playlists`]: the properties, signals,
//! and methods QML sees.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use crate::models::playlists::PlaylistsModelRust;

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
        include!("cxx-qt-lib/qlist.h");
        type QList_i32 = cxx_qt_lib::QList<i32>;
        type QList_i64 = cxx_qt_lib::QList<i64>;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element = "Playlists"]
        #[qml_singleton]
        #[base = QAbstractListModel]
        #[qproperty(i32, count, READ, NOTIFY)]
        /// Playlists can be made and changed: they have loaded.
        #[qproperty(bool, loaded, READ, NOTIFY)]
        /// The shown playlist's row, or -1.
        #[qproperty(i32, current_row, cxx_name = "currentRow", READ, NOTIFY)]
        type PlaylistsModel = super::PlaylistsModelRust;
    }

    // Playlists go by their `ListId` as text.
    unsafe extern "RustQt" {
        #[qinvokable]
        fn select(self: Pin<&mut PlaylistsModel>, row: i32);

        /// The id at `row`, or "".
        #[qinvokable]
        #[cxx_name = "idAt"]
        fn id_at(self: &PlaylistsModel, row: i32) -> QString;

        /// The name at `row`, or "".
        #[qinvokable]
        #[cxx_name = "nameAt"]
        fn name_at(self: &PlaylistsModel, row: i32) -> QString;

        #[qsignal]
        #[cxx_name = "playlistChosen"]
        fn playlist_chosen(self: Pin<&mut PlaylistsModel>, id: QString);

        /// Makes a playlist of `track_ids` and returns its id, or "" for a
        /// blank name or before the playlists have loaded.
        #[qinvokable]
        fn create(self: Pin<&mut PlaylistsModel>, name: &QString, track_ids: &QList_i64)
        -> QString;

        #[qinvokable]
        fn rename(self: Pin<&mut PlaylistsModel>, id: &QString, name: &QString);

        #[qinvokable]
        fn remove(self: Pin<&mut PlaylistsModel>, id: &QString);

        /// Removes the tracks at the main pane's `rows` from the playlist it
        /// shows.
        #[qinvokable]
        #[cxx_name = "removeTracks"]
        fn remove_tracks(self: Pin<&mut PlaylistsModel>, rows: &QList_i32);

        /// Moves the tracks at the main pane's `rows`, keeping their order, to
        /// before its row `to`, or to the end when `to` is past the last.
        #[qinvokable]
        #[cxx_name = "moveTracks"]
        fn move_tracks(self: Pin<&mut PlaylistsModel>, rows: &QList_i32, to: i32);

        /// Writes playlist `id` to `file`, a local `file:` URL as a save
        /// dialog returns. Returns what to tell the user, or "" for a
        /// playlist or file that doesn't exist.
        #[qinvokable]
        #[cxx_name = "exportPlaylist"]
        fn export_playlist(self: &PlaylistsModel, id: &QString, file: &QUrl) -> QString;

        /// Makes a playlist of the library tracks the playlist file `file`
        /// lists, shows it, and returns what to tell the user.
        #[qinvokable]
        #[cxx_name = "importPlaylist"]
        fn import_playlist(self: Pin<&mut PlaylistsModel>, file: &QUrl) -> QString;

        /// `base`, or `base` and a number when a playlist has that name.
        #[qinvokable]
        #[cxx_name = "suggestedName"]
        fn suggested_name_from_qml(self: &PlaylistsModel, base: &QString) -> QString;

        #[qinvokable]
        #[cxx_override]
        fn data(self: &PlaylistsModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &PlaylistsModel, parent: &QModelIndex) -> i32;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &PlaylistsModel) -> QHash_i32_QByteArray;

        #[inherit]
        #[cxx_name = "beginResetModel"]
        fn begin_reset_model(self: Pin<&mut PlaylistsModel>);

        #[inherit]
        #[cxx_name = "endResetModel"]
        fn end_reset_model(self: Pin<&mut PlaylistsModel>);
    }

    impl cxx_qt::Threading for PlaylistsModel {}
    impl cxx_qt::Initialize for PlaylistsModel {}
}
