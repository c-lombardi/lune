//! The session layer's contract surface (`app.session.contracts`): the state
//! the QML-created objects share, and the changes it announces.
//!
//! Features call these functions; the implementation lives in the private
//! `domain` module (`app.session.domain`) and implements [`Session`].
//! Qt-thread delivery, the
//! library writer's save sink, and the engine-facing queue entry stay here as
//! composition pieces, since they carry types from outside the state contract.

pub use crate::session::domain::{
    EngineQueue, Paths, SessionForWriter, entry_of, init, set_writes,
};
pub use crate::session::contract::Session;
pub use session_state_contracts::{Change, Listed, Save};

use std::collections::BTreeSet;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::{Arc, MutexGuard};

use app_core::{
    BrowseState, Catalog, GainSource, LeftOut, ListId, MissingTrack, Playlist, Queue, SortColumn,
    View, WindowState,
};
use cxx_qt::{CxxQtThread, Threading};

fn current() -> &'static dyn Session {
    crate::session::domain::current()
}

/// Calls `changed` on `qt_thread`'s object with each `change`. It is
/// queued, so it never runs inside another object's update.
pub fn on_change<T: Threading + 'static>(
    qt_thread: CxxQtThread<T>,
    change: Change,
    changed: fn(Pin<&mut T>),
) {
    crate::session::domain::on_change(qt_thread, change, changed);
}

pub fn catalog() -> Option<Rc<Catalog>> {
    current().catalog()
}

pub fn set_catalog(catalog: Catalog) {
    current().set_catalog(catalog);
}

pub fn missing() -> Rc<Vec<MissingTrack>> {
    current().missing()
}

pub fn set_missing(tracks: Vec<MissingTrack>) {
    current().set_missing(tracks);
}

pub fn left_out() -> Arc<Vec<LeftOut>> {
    current().left_out()
}

pub fn set_left_out(files: Arc<Vec<LeftOut>>) {
    current().set_left_out(files);
}

pub fn playlists() -> Rc<Vec<Playlist>> {
    current().playlists()
}

pub fn load_playlists(playlists: Vec<Playlist>, unused_id: ListId) {
    current().load_playlists(playlists, unused_id);
}

pub fn playlists_loaded() -> bool {
    current().playlists_loaded()
}

pub fn edit_playlists(edit: impl FnOnce(&mut Vec<Playlist>)) {
    let mut edit = Some(edit);
    current().edit_playlists(&mut |playlists| {
        if let Some(edit) = edit.take() {
            edit(playlists);
        }
    });
}

pub fn create_playlist(name: String, track_ids: Vec<i64>) -> Option<ListId> {
    current().create_playlist(name, track_ids)
}

pub fn forget_tracks(track_ids: &[i64]) {
    current().forget_tracks(track_ids);
}

pub fn listed(track_ids: &[i64]) -> Listed {
    current().listed(track_ids)
}

pub fn view() -> Rc<View> {
    current().view()
}

pub fn set_view(view: View, reset: bool) {
    current().set_view(view, reset);
}

pub fn saved_window() -> &'static WindowState {
    current().saved_window()
}

pub fn browse() -> BrowseState {
    current().browse()
}

pub fn set_browse(browse: BrowseState) {
    current().set_browse(browse);
}

pub fn hidden_columns() -> BTreeSet<SortColumn> {
    current().hidden_columns()
}

pub fn set_hidden_columns(hidden: BTreeSet<SortColumn>) {
    current().set_hidden_columns(hidden);
}

pub fn volume() -> (f64, bool) {
    current().volume()
}

#[expect(
    dead_code,
    reason = "part of the contract for features that do not write it yet"
)]
pub fn set_volume(level: f64, muted: bool) {
    current().set_volume(level, muted);
}

pub fn has_folders() -> bool {
    current().has_folders()
}

pub fn set_has_folders(has_folders: bool) {
    current().set_has_folders(has_folders);
}

pub fn now_playing() -> Option<i64> {
    current().now_playing()
}

#[expect(
    dead_code,
    reason = "part of the contract for features that do not write it yet"
)]
pub fn set_now_playing(track_id: Option<i64>) {
    current().set_now_playing(track_id);
}

pub fn lock_queue() -> MutexGuard<'static, Queue> {
    current().lock_queue()
}

#[expect(
    dead_code,
    reason = "part of the contract for features that do not write it yet"
)]
pub fn queue_edited() {
    current().queue_edited();
}

pub fn output_device_changed() {
    current().output_device_changed();
}

pub fn gapless_changed() {
    current().gapless_changed();
}

pub fn replaygain_changed() {
    current().replaygain_changed();
}

pub fn subscribe(change: Change, listener: impl Fn() + 'static) {
    current().subscribe(change, Box::new(listener));
}

pub fn report_error(message: &str) {
    current().report_error(message);
}

pub fn subscribe_errors(listener: impl Fn(&str) + Send + 'static) {
    current().subscribe_errors(Box::new(listener));
}

pub fn set_gain_source(source: Arc<dyn GainSource>) {
    current().set_gain_source(source);
}

pub fn save(what: Save) {
    current().save(what);
}

pub fn finish_saving() {
    current().finish_saving();
}
pub(crate) use crate::session_contracts as contract;
mod domain;
