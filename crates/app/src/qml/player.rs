//! The bridge to Qt for [`crate::api::player`]: the properties, signals, and
//! methods QML sees.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use crate::api::player::PlayerControllerRust;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;
        include!("cxx-qt-lib/qlist.h");
        type QList_i32 = cxx_qt_lib::QList<i32>;
        type QList_i64 = cxx_qt_lib::QList<i64>;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element = "Player"]
        #[qml_singleton]
        #[qproperty(bool, available, READ, NOTIFY)]
        #[qproperty(bool, playing, READ, NOTIFY)]
        #[qproperty(bool, has_track, cxx_name = "hasTrack", READ, NOTIFY)]
        #[qproperty(f64, position, READ, NOTIFY)]
        #[qproperty(f64, duration, READ, NOTIFY)]
        #[qproperty(QString, title, READ, NOTIFY)]
        #[qproperty(QString, artist, READ, NOTIFY)]
        #[qproperty(QString, album, READ, NOTIFY)]
        #[qproperty(QUrl, cover, READ, NOTIFY)]
        #[qproperty(i64, current_track_id, cxx_name = "currentTrackId", READ, NOTIFY)]
        #[qproperty(i32, queue_index, cxx_name = "queueIndex", READ, NOTIFY)]
        #[qproperty(bool, shuffle, READ, NOTIFY)]
        /// `Repeat::index`: 0 off, 1 all, 2 one.
        #[qproperty(i32, repeat, READ, NOTIFY)]
        #[qproperty(f64, volume, READ, NOTIFY)]
        #[qproperty(bool, muted, READ, NOTIFY)]
        type PlayerController = super::PlayerControllerRust;
    }

    // Each `source` is a list of tracks by its name in `Selection::new`, and
    // `rows` are some of its rows, in any order.
    unsafe extern "RustQt" {
        /// From the main pane, replaces the queue with the whole view and
        /// plays from `row`; from the queue, plays its `row`.
        #[qinvokable]
        fn play(self: Pin<&mut PlayerController>, source: &QString, row: i32);

        /// Inserts the rows' tracks after the current track.
        #[qinvokable]
        #[cxx_name = "playNext"]
        fn play_next(self: Pin<&mut PlayerController>, source: &QString, rows: &QList_i32);

        #[qinvokable]
        #[cxx_name = "addToQueue"]
        fn add_to_queue(self: Pin<&mut PlayerController>, source: &QString, rows: &QList_i32);

        /// `playlist` is its `ListId` as text.
        #[qinvokable]
        #[cxx_name = "addToPlaylist"]
        fn add_to_playlist(
            self: Pin<&mut PlayerController>,
            source: &QString,
            rows: &QList_i32,
            playlist: &QString,
        );

        /// The rows' track ids, in list order.
        #[qinvokable]
        #[cxx_name = "trackIds"]
        fn track_ids(self: &PlayerController, source: &QString, rows: &QList_i32) -> QList_i64;

        /// The track at `row`, or -1 when it isn't in the library.
        #[qinvokable]
        #[cxx_name = "trackId"]
        fn track_id(self: &PlayerController, source: &QString, row: i32) -> i64;

        #[qinvokable]
        #[cxx_name = "removeQueueRows"]
        fn remove_queue_rows(self: Pin<&mut PlayerController>, rows: &QList_i32);

        /// Moves the queue's `rows`, keeping their order, to before the row
        /// now at `to`.
        #[qinvokable]
        #[cxx_name = "moveQueueRows"]
        fn move_queue_rows(self: Pin<&mut PlayerController>, rows: &QList_i32, to: i32);

        #[qinvokable]
        #[cxx_name = "clearQueue"]
        fn clear_queue(self: Pin<&mut PlayerController>);

        #[qinvokable]
        #[cxx_name = "setShuffle"]
        fn set_shuffle_from_qml(self: Pin<&mut PlayerController>, on: bool);

        /// Steps to the next repeat mode: off, all, one, and off again.
        #[qinvokable]
        #[cxx_name = "cycleRepeat"]
        fn cycle_repeat(self: Pin<&mut PlayerController>);

        #[qinvokable]
        #[cxx_name = "togglePause"]
        fn toggle_pause(self: Pin<&mut PlayerController>);

        #[qinvokable]
        fn next(self: Pin<&mut PlayerController>);

        #[qinvokable]
        fn previous(self: Pin<&mut PlayerController>);

        #[qinvokable]
        fn seek(self: Pin<&mut PlayerController>, seconds: f64);

        /// Seeks relative to the current position.
        #[qinvokable]
        #[cxx_name = "seekBy"]
        fn seek_by(self: Pin<&mut PlayerController>, seconds: f64);

        #[qinvokable]
        #[cxx_name = "setVolume"]
        fn set_volume_from_qml(self: Pin<&mut PlayerController>, volume: f64);

        /// Silences output while keeping the volume; a volume change unmutes.
        #[qinvokable]
        #[cxx_name = "toggleMute"]
        fn toggle_mute(self: Pin<&mut PlayerController>);

        /// `seconds` as the now-playing bar shows a time.
        #[qinvokable]
        fn clock(self: &PlayerController, seconds: f64) -> QString;

    }

    impl cxx_qt::Threading for PlayerController {}
    impl cxx_qt::Initialize for PlayerController {}
}
