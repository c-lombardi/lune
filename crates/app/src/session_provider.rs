//! The app's view of the session state: the state lives in
//! `crates/app/qml.api.domain.session/bench+library+player+preferences+queue+startup+window_layout`, and this module adds the Qt-side
//! pieces it needs — its changes delivered on the Qt thread, and the library
//! writer as its save sink — and what the library writer reads back from it.

pub use session_state::*;

use std::collections::BTreeSet;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::{Arc, MutexGuard};

use cxx_qt::{CxxQtThread, Threading};
use lune_core::{
    BrowseState, Catalog, GainSource, LeftOut, ListId, MissingTrack, Playlist, Queue, SortColumn,
    View, WindowState,
};

use crate::library::data::SessionSaves;
use crate::library::data::writer::Writes;

/// Calls `changed` on `qt_thread`'s object with each `change`. It is
/// queued, so it never runs inside another object's update.
pub fn on_change<T: Threading + 'static>(
    qt_thread: CxxQtThread<T>,
    change: Change,
    changed: fn(Pin<&mut T>),
) {
    subscribe(change, move || {
        // An error means the object is gone (the app is quitting).
        let _ = qt_thread.queue(changed);
    });
}

/// Where the session sends its saves: the library writer's.
pub fn set_writes(writes: Writes) {
    session_state::set_save_sink(Box::new(writes));
}

/// The session, as the library writer reads it to save the queue, and as
/// where a save that failed is shown.
pub struct SessionForWriter;

pub struct AppSession;

static APP: AppSession = AppSession;

/// The one implementation the session contract's facade reaches.
pub fn current() -> &'static dyn app_session_contracts::Session {
    &APP
}

impl app_session_contracts::Session for AppSession {
    fn catalog(&self) -> Option<Rc<Catalog>> {
        self::catalog()
    }

    fn set_catalog(&self, catalog: Catalog) {
        self::set_catalog(catalog);
    }

    fn missing(&self) -> Rc<Vec<MissingTrack>> {
        self::missing()
    }

    fn set_missing(&self, tracks: Vec<MissingTrack>) {
        self::set_missing(tracks);
    }

    fn left_out(&self) -> Arc<Vec<LeftOut>> {
        self::left_out()
    }

    fn set_left_out(&self, files: Arc<Vec<LeftOut>>) {
        self::set_left_out(files);
    }

    fn playlists(&self) -> Rc<Vec<Playlist>> {
        self::playlists()
    }

    fn load_playlists(&self, playlists: Vec<Playlist>, unused_id: ListId) {
        self::load_playlists(playlists, unused_id);
    }

    fn playlists_loaded(&self) -> bool {
        self::playlists_loaded()
    }

    fn edit_playlists(&self, edit: &mut dyn FnMut(&mut Vec<Playlist>)) {
        self::edit_playlists(|playlists| edit(playlists));
    }

    fn create_playlist(&self, name: String, track_ids: Vec<i64>) -> Option<ListId> {
        self::create_playlist(name, track_ids)
    }

    fn forget_tracks(&self, track_ids: &[i64]) {
        self::forget_tracks(track_ids);
    }

    fn listed(&self, track_ids: &[i64]) -> Listed {
        self::listed(track_ids)
    }

    fn view(&self) -> Rc<View> {
        self::view()
    }

    fn set_view(&self, view: View, reset: bool) {
        self::set_view(view, reset);
    }

    fn saved_window(&self) -> &'static WindowState {
        self::saved_window()
    }

    fn browse(&self) -> BrowseState {
        self::browse()
    }

    fn set_browse(&self, browse: BrowseState) {
        self::set_browse(browse);
    }

    fn hidden_columns(&self) -> BTreeSet<SortColumn> {
        self::hidden_columns()
    }

    fn set_hidden_columns(&self, hidden: BTreeSet<SortColumn>) {
        self::set_hidden_columns(hidden);
    }

    fn volume(&self) -> (f64, bool) {
        self::volume()
    }

    fn set_volume(&self, level: f64, muted: bool) {
        self::set_volume(level, muted);
    }

    fn has_folders(&self) -> bool {
        self::has_folders()
    }

    fn set_has_folders(&self, has_folders: bool) {
        self::set_has_folders(has_folders);
    }

    fn now_playing(&self) -> Option<i64> {
        self::now_playing()
    }

    fn set_now_playing(&self, track_id: Option<i64>) {
        self::set_now_playing(track_id);
    }

    fn lock_queue(&self) -> MutexGuard<'static, Queue> {
        self::lock_queue()
    }

    fn queue_edited(&self) {
        self::queue_edited();
    }

    fn output_device_changed(&self) {
        self::output_device_changed();
    }

    fn gapless_changed(&self) {
        self::gapless_changed();
    }

    fn replaygain_changed(&self) {
        self::replaygain_changed();
    }

    fn subscribe(&self, change: Change, listener: Box<dyn Fn()>) {
        self::subscribe(change, move || listener());
    }

    fn report_error(&self, message: &str) {
        self::report_error(message);
    }

    fn subscribe_errors(&self, listener: Box<dyn Fn(&str) + Send>) {
        self::subscribe_errors(move |message| listener(message));
    }

    fn set_gain_source(&self, source: Arc<dyn GainSource>) {
        self::set_gain_source(source);
    }

    fn save(&self, what: Save) {
        self::save(what);
    }

    fn finish_saving(&self) {
        self::finish_saving();
    }
}

impl SessionSaves for SessionForWriter {
    fn snapshot(&self) -> lune_core::QueueSnapshot {
        lock_queue().snapshot()
    }

    fn cursor(&self) -> lune_core::QueueCursor {
        lock_queue().cursor_state()
    }

    fn report(&self, message: &str) {
        report_error(message);
    }
}
