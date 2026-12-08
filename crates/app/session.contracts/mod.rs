//! The contract between the app's features and the session state they share.
//!
//! The session is its own layer: it owns the catalog, the current view, the
//! queue, the playlists and the settings the UI shows, and announces every
//! change through [`Change`]. Features read and write it only through
//! [`Session`]; the implementation and its Qt-thread delivery stay in the app.
//!
//! Called by `api`, by `models`, and by this layer's own `domain.rs`, which
//! implements [`Session`].
//!
//! This is the dotted folder beside `session/`, named for the access path;
//! `session/mod.rs` re-exports it as its `contract`.

use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::{Arc, MutexGuard};

use app_core::{
    BrowseState, Catalog, GainSource, LeftOut, ListId, MissingTrack, Playlist, Queue, SortColumn,
    View, WindowState,
};
use session_state_contracts::{Change, Listed, Save};

/// The state the QML-created objects share.
///
/// A feature reads what it shows and writes what its controls mean; it never
/// reaches into the session's own structures. Change delivery is part of the
/// contract: `subscribe` hears only the [`Change`] it names, and
/// `report_error` goes to the error listeners.
pub trait Session: Send + Sync {
    fn catalog(&self) -> Option<Rc<Catalog>>;
    fn set_catalog(&self, catalog: Catalog);
    fn missing(&self) -> Rc<Vec<MissingTrack>>;
    fn set_missing(&self, tracks: Vec<MissingTrack>);
    fn left_out(&self) -> Arc<Vec<LeftOut>>;
    fn set_left_out(&self, files: Arc<Vec<LeftOut>>);
    fn playlists(&self) -> Rc<Vec<Playlist>>;
    fn load_playlists(&self, playlists: Vec<Playlist>, unused_id: ListId);
    fn playlists_loaded(&self) -> bool;
    fn edit_playlists(&self, edit: &mut dyn FnMut(&mut Vec<Playlist>));
    fn create_playlist(&self, name: String, track_ids: Vec<i64>) -> Option<ListId>;
    fn forget_tracks(&self, track_ids: &[i64]);
    fn listed(&self, track_ids: &[i64]) -> Listed;
    fn view(&self) -> Rc<View>;
    fn set_view(&self, view: View, reset: bool);
    fn saved_window(&self) -> &'static WindowState;
    fn browse(&self) -> BrowseState;
    fn set_browse(&self, browse: BrowseState);
    fn hidden_columns(&self) -> BTreeSet<SortColumn>;
    fn set_hidden_columns(&self, hidden: BTreeSet<SortColumn>);
    fn volume(&self) -> (f64, bool);
    fn set_volume(&self, level: f64, muted: bool);
    fn has_folders(&self) -> bool;
    fn set_has_folders(&self, has_folders: bool);
    fn now_playing(&self) -> Option<i64>;
    fn set_now_playing(&self, track_id: Option<i64>);
    fn lock_queue(&self) -> MutexGuard<'static, Queue>;
    fn queue_edited(&self);
    fn output_device_changed(&self);
    fn gapless_changed(&self);
    fn replaygain_changed(&self);
    fn subscribe(&self, change: Change, listener: Box<dyn Fn()>);
    fn report_error(&self, message: &str);
    fn subscribe_errors(&self, listener: Box<dyn Fn(&str) + Send>);
    fn set_gain_source(&self, source: Arc<dyn GainSource>);
    fn save(&self, what: Save);
    fn finish_saving(&self);
}
