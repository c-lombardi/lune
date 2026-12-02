//! The bridge to Qt for [`crate::models::filters`]: the properties, signals,
//! and methods QML sees.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use crate::models::filters::FilterModelRust;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtCore/QAbstractListModel>);
        type QAbstractListModel;

        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element = "Filters"]
        #[qml_singleton]
        #[base = QAbstractListModel]
        #[qproperty(bool, loading)]
        #[qproperty(i32, current_row, cxx_name = "currentRow", READ, NOTIFY)]
        #[qproperty(QString, title, READ, NOTIFY)]
        #[qproperty(i32, track_count, cxx_name = "trackCount", READ, NOTIFY)]
        /// The sort menu's items; see `sort_menu::menu_variant`.
        #[qproperty(QVariant, sort_menu, cxx_name = "sortMenu", READ, NOTIFY)]
        /// The column headings; see `sort_menu::headings_variant`.
        #[qproperty(QVariant, sort_headings, cxx_name = "sortHeadings", READ, NOTIFY)]
        /// `SourcesModel`'s `kind` of the source.
        #[qproperty(QString, source_kind, cxx_name = "sourceKind", READ, NOTIFY)]
        /// The main pane is a track list, not albums with covers.
        #[qproperty(bool, flat, READ, NOTIFY)]
        /// A playlist in its own order, with no search, so its tracks can be
        /// moved.
        #[qproperty(bool, reorderable, READ, NOTIFY)]
        /// Why the main pane shows no tracks, or empty; see [`EmptyPane`].
        #[qproperty(QString, empty_hint, cxx_name = "emptyHint", READ, NOTIFY)]
        /// The heading of the empty library's screen, or empty when it isn't
        /// shown.
        #[qproperty(QString, empty_library, cxx_name = "emptyLibrary", READ, NOTIFY)]
        /// The empty library's screen offers to add a folder: there are none.
        #[qproperty(bool, offer_add_folder, cxx_name = "offerAddFolder", READ, NOTIFY)]
        type FilterModel = super::FilterModelRust;
    }

    unsafe extern "RustQt" {
        /// Groupings go by `Grouping::name`.
        #[qinvokable]
        #[cxx_name = "setGrouping"]
        fn set_grouping_from_qml(self: Pin<&mut FilterModel>, grouping: &QString);

        /// Playlists go by their `ListId` as text.
        #[qinvokable]
        #[cxx_name = "showPlaylist"]
        fn show_playlist(self: Pin<&mut FilterModel>, id: &QString);

        /// Shows the playlist shown last in this run, or the first by name.
        #[qinvokable]
        #[cxx_name = "showPlaylists"]
        fn show_playlists(self: Pin<&mut FilterModel>);

        #[qinvokable]
        fn select(self: Pin<&mut FilterModel>, row: i32);

        /// Selects track `track_id`'s album in the Albums grouping, and
        /// clears the search, which could hide it.
        #[qinvokable]
        #[cxx_name = "showAlbum"]
        fn show_album(self: Pin<&mut FilterModel>, track_id: i64);

        /// The search was dropped here, so QML empties its field.
        #[qsignal]
        #[cxx_name = "searchCleared"]
        fn search_cleared(self: Pin<&mut FilterModel>);

        /// The rows were rebuilt and the current row set. `reset` is false
        /// when the list should keep its position (a rescan, or a play in
        /// Recently Played).
        #[qsignal]
        fn refreshed(self: Pin<&mut FilterModel>, reset: bool);

        /// A click on column `column`'s heading. Columns go by
        /// `SortColumn::name`.
        #[qinvokable]
        #[cxx_name = "sortBy"]
        fn sort_by(self: Pin<&mut FilterModel>, column: &QString);

        /// A pick from the sort menu; see `menu_choice`.
        #[qinvokable]
        #[cxx_name = "setSort"]
        fn set_sort(self: Pin<&mut FilterModel>, column: &QString, descending: bool);

        #[qinvokable]
        #[cxx_name = "setSearch"]
        fn set_search(self: Pin<&mut FilterModel>, text: &QString);

        #[qinvokable]
        #[cxx_override]
        fn data(self: &FilterModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &FilterModel, parent: &QModelIndex) -> i32;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &FilterModel) -> QHash_i32_QByteArray;

        #[inherit]
        #[cxx_name = "beginResetModel"]
        fn begin_reset_model(self: Pin<&mut FilterModel>);

        #[inherit]
        #[cxx_name = "endResetModel"]
        fn end_reset_model(self: Pin<&mut FilterModel>);
    }

    impl cxx_qt::Threading for FilterModel {}
    impl cxx_qt::Initialize for FilterModel {}
}
