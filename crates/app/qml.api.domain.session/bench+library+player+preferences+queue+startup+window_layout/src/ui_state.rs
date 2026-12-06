use std::collections::BTreeSet;
use std::rc::Rc;
use std::sync::Arc;

use lune_core::{BrowseState, Catalog, LeftOut, ListId, MissingTrack, Playlist, SortColumn, View};

use crate::Change;

/// The UI thread's state, kept in a thread-local.
#[derive(Default)]
pub(crate) struct UiState {
    pub(crate) catalog: Option<Rc<Catalog>>,
    pub(crate) view: Rc<View>,
    pub(crate) missing: Rc<Vec<MissingTrack>>,
    pub(crate) left_out: Arc<Vec<LeftOut>>,
    pub(crate) playlists: Rc<Vec<Playlist>>,
    /// For the next new playlist; `None` until the playlists have loaded.
    pub(crate) unused_playlist_id: Option<ListId>,
    pub(crate) browse: Option<BrowseState>,
    pub(crate) hidden_columns: Option<BTreeSet<SortColumn>>,
    /// The level (0.0 to 1.0) and whether it is muted.
    pub(crate) volume: Option<(f64, bool)>,
    pub(crate) has_folders: bool,
    pub(crate) now_playing: Option<i64>,
    pub(crate) listeners: Vec<(Change, Rc<dyn Fn()>)>,
}
