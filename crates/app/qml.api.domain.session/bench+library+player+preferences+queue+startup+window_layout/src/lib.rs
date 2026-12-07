//! The state the QML-facing objects use. QML creates those objects without
//! constructor arguments, so the state they read and write lives here: the
//! catalog and current view (UI thread only), and the queue (reached by the
//! output buffer handler thread through [`EngineQueue`]). Its directory names
//! the features
//! that depend on it. Objects that show it subscribe to its
//! [`Change`]s with [`subscribe`]. The app's Qt bridge turns a subscription
//! into a queued call on the Qt thread.

use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet};
use std::rc::Rc;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError, RwLock};
use std::time::SystemTime;

mod engine_queue;
mod error_listener;
mod listed;
mod paths;
mod ui_state;

pub use engine_queue::EngineQueue;
pub(crate) use error_listener::ErrorListener;
pub use listed::Listed;
use lune_core::{
    BrowseState, Catalog, GainSource, LeftOut, ListId, MissingTrack, Playlist, Queue, QueueItem,
    SlotId, SortColumn, Unity, View, WindowState,
};
use lune_engine::{EntryId, PlayQueue, QueueEntry};
pub use paths::Paths;
pub use session_state_contracts::{Change, Save, SaveSink};
pub(crate) use ui_state::UiState;

static PATHS: OnceLock<Paths> = OnceLock::new();

/// Sets where the session reads its saved state from. Called once, at
/// startup; unset in tests, where nothing has been saved.
pub fn init(paths: Paths) {
    let _ = PATHS.set(paths);
}

fn configured() -> &'static Paths {
    PATHS.get_or_init(Paths::default)
}

thread_local! {
    // Only the getters and setters below touch it, and none of them calls
    // into Qt while it is borrowed (Qt can call back into a model).
    static UI: RefCell<UiState> = RefCell::default();
}

pub fn catalog() -> Option<Rc<Catalog>> {
    UI.with_borrow(|ui| ui.catalog.clone())
}

pub fn set_catalog(catalog: Catalog) {
    UI.with_borrow_mut(|ui| ui.catalog = Some(Rc::new(catalog)));
    notify(Change::Catalog);
}

pub fn missing() -> Rc<Vec<MissingTrack>> {
    UI.with_borrow(|ui| Rc::clone(&ui.missing))
}

pub fn set_missing(tracks: Vec<MissingTrack>) {
    UI.with_borrow_mut(|ui| ui.missing = Rc::new(tracks));
    notify(Change::Missing);
}

/// What the scans saw but didn't add, shared with the library thread.
pub fn left_out() -> Arc<Vec<LeftOut>> {
    UI.with_borrow(|ui| Arc::clone(&ui.left_out))
}

pub fn set_left_out(files: Arc<Vec<LeftOut>>) {
    UI.with_borrow_mut(|ui| ui.left_out = files);
    notify(Change::LeftOut);
}

pub fn playlists() -> Rc<Vec<Playlist>> {
    UI.with_borrow(|ui| Rc::clone(&ui.playlists))
}

/// The playlists as stored, and an id no stored list has. Until this is
/// called, the playlists can't be edited: a save would replace the stored
/// ones with none.
pub fn load_playlists(playlists: Vec<Playlist>, unused_id: ListId) {
    UI.with_borrow_mut(|ui| ui.unused_playlist_id = Some(unused_id));
    set_playlists(playlists);
}

pub fn playlists_loaded() -> bool {
    UI.with_borrow(|ui| ui.unused_playlist_id.is_some())
}

fn set_playlists(playlists: Vec<Playlist>) {
    UI.with_borrow_mut(|ui| ui.playlists = Rc::new(playlists));
    notify(Change::Playlists);
}

/// Changes the playlists: the change shows now, and the DB is updated in
/// the background. Does nothing before they have loaded.
pub fn edit_playlists(edit: impl FnOnce(&mut Vec<Playlist>)) {
    if !playlists_loaded() {
        tracing::warn!("a playlist edit before the playlists loaded is dropped");
        return;
    }
    let mut playlists = Vec::clone(&playlists());
    edit(&mut playlists);
    save(Save::Playlists(playlists.clone()));
    set_playlists(playlists);
}

/// Makes a playlist and returns its id, or `None` before the playlists have
/// loaded.
pub fn create_playlist(name: String, track_ids: Vec<i64>) -> Option<ListId> {
    let id = UI.with_borrow_mut(|ui| {
        let id = ui.unused_playlist_id?;
        ui.unused_playlist_id = Some(id.next());
        Some(id)
    })?;
    edit_playlists(|playlists| {
        playlists.push(Playlist {
            id,
            name,
            track_ids,
        });
    });
    Some(id)
}

/// Takes tracks deleted from the library out of the playlists and the queue.
/// A playing track that is taken out plays on, and the one that took its
/// place follows, as when the user removes it.
pub fn forget_tracks(track_ids: &[i64]) {
    let deleted: HashSet<i64> = track_ids.iter().copied().collect();
    if playlists()
        .iter()
        .any(|p| p.track_ids.iter().any(|id| deleted.contains(id)))
    {
        edit_playlists(|playlists| {
            for playlist in playlists {
                playlist.track_ids.retain(|id| !deleted.contains(id));
            }
        });
    }
    let forgot = {
        let mut queue = lock_queue();
        let slots: Vec<SlotId> = queue
            .items()
            .iter()
            .filter(|item| deleted.contains(&item.track_id))
            .map(|item| item.slot)
            .collect();
        queue.remove(&slots);
        !slots.is_empty()
    };
    if forgot {
        notify(Change::QueueForgot);
    }
}

impl Listed {
    pub fn of(track_ids: &[i64], playlists: &[Playlist], queue: &Queue) -> Self {
        let tracks: HashSet<i64> = track_ids.iter().copied().collect();
        let mut in_playlists = HashSet::new();
        let mut holding = 0;
        for playlist in playlists {
            let mut held = false;
            for &id in playlist.track_ids.iter().filter(|id| tracks.contains(id)) {
                in_playlists.insert(id);
                held = true;
            }
            holding += usize::from(held);
        }
        let queued: HashSet<i64> = queue
            .items()
            .iter()
            .map(|item| item.track_id)
            .filter(|id| tracks.contains(id))
            .collect();
        Self {
            in_playlists: in_playlists.len(),
            playlists: holding,
            queued: queued.len(),
        }
    }

    /// Whether deleting the tracks takes anything out of the queue or a playlist.
    pub fn any(&self) -> bool {
        self.in_playlists > 0 || self.queued > 0
    }

    /// What deleting the tracks takes them out of, if anything.
    pub fn summary(&self) -> Option<String> {
        let from_playlists = format!(
            "{} track(s) will be taken out of {} playlist(s)",
            self.in_playlists, self.playlists
        );
        match (self.in_playlists > 0, self.queued > 0) {
            (true, true) => Some(format!(
                "{from_playlists}, and {} out of the queue.",
                self.queued
            )),
            (true, false) => Some(format!("{from_playlists}.")),
            (false, true) => Some(format!(
                "{} track(s) will be taken out of the queue.",
                self.queued
            )),
            (false, false) => None,
        }
    }
}

/// [`Listed::of`] the playlists and queue as they are now.
pub fn listed(track_ids: &[i64]) -> Listed {
    Listed::of(track_ids, &playlists(), &lock_queue())
}

/// The main pane's track list: what a double-click puts in the queue.
pub fn view() -> Rc<View> {
    UI.with_borrow(|ui| Rc::clone(&ui.view))
}

pub fn set_view(view: View, reset: bool) {
    UI.with_borrow_mut(|ui| ui.view = Rc::new(view));
    notify(if reset {
        Change::View
    } else {
        Change::ViewRefreshed
    });
}

/// The window as the last run left it. `--bench` always starts from the
/// defaults, so its timings are comparable.
pub fn saved_window() -> &'static WindowState {
    static SAVED: OnceLock<WindowState> = OnceLock::new();
    SAVED.get_or_init(|| {
        let paths = configured();
        if paths.bench {
            return WindowState::default();
        }
        WindowState::load(&paths.window_state_path).unwrap_or_else(|err| {
            tracing::warn!(%err, "the window opens with its default layout");
            WindowState::default()
        })
    })
}

/// What the main pane shows now; until the library loads, what it showed
/// in the last run.
pub fn browse() -> BrowseState {
    UI.with_borrow(|ui| ui.browse.clone())
        .unwrap_or_else(|| saved_window().browse.clone())
}

pub fn set_browse(browse: BrowseState) {
    let changed = UI.with_borrow_mut(|ui| ui.browse.replace(browse.clone()) != Some(browse));
    if changed {
        notify(Change::Browse);
    }
}

/// The main pane's hidden columns; until changed, as the last run left them.
pub fn hidden_columns() -> BTreeSet<SortColumn> {
    UI.with_borrow(|ui| ui.hidden_columns.clone())
        .unwrap_or_else(|| saved_window().hidden_columns.clone())
}

pub fn set_hidden_columns(hidden: BTreeSet<SortColumn>) {
    let changed =
        UI.with_borrow_mut(|ui| ui.hidden_columns.replace(hidden.clone()) != Some(hidden));
    if changed {
        notify(Change::Columns);
    }
}

/// The player's volume and mute; until changed, as the last run left them.
pub fn volume() -> (f64, bool) {
    UI.with_borrow(|ui| ui.volume).unwrap_or_else(|| {
        let saved = saved_window();
        let level = f64::from(saved.volume_percent) / f64::from(lune_core::MAX_VOLUME_PERCENT);
        (level, saved.muted)
    })
}

pub fn set_volume(level: f64, muted: bool) {
    UI.with_borrow_mut(|ui| ui.volume = Some((level, muted)));
}

/// Whether the library has any folders, as the library thread last said.
pub fn has_folders() -> bool {
    UI.with_borrow(|ui| ui.has_folders)
}

pub fn set_has_folders(has_folders: bool) {
    let changed =
        UI.with_borrow_mut(|ui| std::mem::replace(&mut ui.has_folders, has_folders) != has_folders);
    if changed {
        notify(Change::Folders);
    }
}

/// The track id of the queue's current track, which the views mark.
pub fn now_playing() -> Option<i64> {
    UI.with_borrow(|ui| ui.now_playing)
}

pub fn set_now_playing(track_id: Option<i64>) {
    let changed =
        UI.with_borrow_mut(|ui| std::mem::replace(&mut ui.now_playing, track_id) != track_id);
    if changed {
        notify(Change::NowPlaying);
    }
}

/// Playback of track `track_id` started: Recently Played changes now, and
/// the DB is updated in the background.
pub fn record_play(track_id: i64) {
    let at = SystemTime::now();
    if let Some(catalog) = catalog() {
        catalog.record_play(track_id, at);
    }
    save(Save::Play(track_id, at));
    notify(Change::Played);
}

pub fn queue() -> &'static Arc<Mutex<Queue>> {
    static QUEUE: OnceLock<Arc<Mutex<Queue>>> = OnceLock::new();
    QUEUE.get_or_init(Arc::default)
}

pub fn lock_queue() -> MutexGuard<'static, Queue> {
    lock(queue())
}

fn lock(queue: &Mutex<Queue>) -> MutexGuard<'_, Queue> {
    // Every edit leaves the queue consistent before it can panic.
    queue.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn output_device_changed() {
    notify(Change::OutputDevice);
}

pub fn gapless_changed() {
    notify(Change::Gapless);
}

pub fn replaygain_changed() {
    notify(Change::ReplayGain);
}

/// Call after editing the queue through [`lock_queue`].
pub fn queue_edited() {
    notify(Change::Queue);
}

pub fn subscribe(change: Change, listener: impl Fn() + 'static) {
    UI.with_borrow_mut(|ui| ui.listeners.push((change, Rc::new(listener))));
}

fn notify(change: Change) {
    // Cloned so a listener can use the state, or subscribe, while it runs.
    let listeners: Vec<_> = UI.with_borrow(|ui| {
        ui.listeners
            .iter()
            .filter(|(heard, _)| *heard == change)
            .map(|(_, listener)| Rc::clone(listener))
            .collect()
    });
    for listener in listeners {
        listener();
    }
}

fn error_listeners() -> &'static Mutex<Vec<ErrorListener>> {
    static LISTENERS: OnceLock<Mutex<Vec<ErrorListener>>> = OnceLock::new();
    LISTENERS.get_or_init(Mutex::default)
}

/// Logs `message` and shows it to the user; call from any thread.
pub fn report_error(message: &str) {
    tracing::error!("{message}");
    let listeners = error_listeners()
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    for listener in listeners.iter() {
        listener(message);
    }
}

/// `listener` is called, on the thread that reports, with each error.
pub fn subscribe_errors(listener: impl Fn(&str) + Send + 'static) {
    error_listeners()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(Box::new(listener));
}

fn gain_source() -> &'static RwLock<Arc<dyn GainSource>> {
    static SOURCE: OnceLock<RwLock<Arc<dyn GainSource>>> = OnceLock::new();
    SOURCE.get_or_init(|| RwLock::new(Arc::new(Unity)))
}

/// Entries made from now on play at the gain `source` chooses.
pub fn set_gain_source(source: Arc<dyn GainSource>) {
    *gain_source()
        .write()
        .unwrap_or_else(PoisonError::into_inner) = source;
}

pub fn entry(item: &QueueItem, shuffled: bool) -> QueueEntry {
    let source = gain_source().read().unwrap_or_else(PoisonError::into_inner);
    entry_with(&**source, item, shuffled)
}

/// The entry for `slot`, as it is queued now, or `None` when it isn't.
pub fn entry_of(slot: SlotId) -> Option<QueueEntry> {
    let queue = lock_queue();
    let source = gain_source().read().unwrap_or_else(PoisonError::into_inner);
    entry_in(&**source, &queue, EntryId(slot.0))
}

fn entry_with(source: &dyn GainSource, item: &QueueItem, shuffled: bool) -> QueueEntry {
    QueueEntry {
        gain: source.gain(&item.replaygain, shuffled),
        ..QueueEntry::new(EntryId(item.slot.0), item.path.clone())
    }
}

fn entry_in(source: &dyn GainSource, queue: &Queue, id: EntryId) -> Option<QueueEntry> {
    let item = queue.items().get(queue.index_of(SlotId(id.0))?)?;
    Some(entry_with(source, item, queue.shuffle()))
}

impl PlayQueue for EngineQueue {
    fn entry(&self, id: EntryId) -> Option<QueueEntry> {
        let queue = lock_queue();
        let source = gain_source().read().unwrap_or_else(PoisonError::into_inner);
        entry_in(&**source, &queue, id)
    }

    fn next_after(&self, id: EntryId) -> Option<QueueEntry> {
        let queue = lock_queue();
        let shuffled = queue.shuffle();
        queue
            .follow_after(SlotId(id.0))
            .map(|item| entry(item, shuffled))
    }

    fn previous_before(&self, id: EntryId) -> Option<QueueEntry> {
        let queue = lock_queue();
        let shuffled = queue.shuffle();
        queue
            .skip_before(SlotId(id.0))
            .map(|item| entry(item, shuffled))
    }

    fn skip_after(&self, id: EntryId) -> Option<QueueEntry> {
        let queue = lock_queue();
        let shuffled = queue.shuffle();
        queue
            .skip_after(SlotId(id.0))
            .map(|item| entry(item, shuffled))
    }
}

fn sink() -> &'static Mutex<Option<Box<dyn SaveSink>>> {
    static SINK: OnceLock<Mutex<Option<Box<dyn SaveSink>>>> = OnceLock::new();
    SINK.get_or_init(Mutex::default)
}

/// Where [`save`] sends the saves: the library writer's, in the app.
pub fn set_save_sink(to: Box<dyn SaveSink>) {
    *sink().lock().unwrap_or_else(PoisonError::into_inner) = Some(to);
}

/// Saves the queue, a play, or the playlists on the library writer; bursts
/// of queue or playlist saves are coalesced into one.
pub fn save(what: Save) {
    if let Some(sink) = sink()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .as_ref()
    {
        sink.save(what);
    }
}

/// Waits for pending saves; call before exiting.
pub fn finish_saving() {
    let sink = sink().lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(sink) = sink {
        sink.flush();
    }
}

#[cfg(test)]
mod test_util;

#[cfg(test)]
#[path = "session_test.rs"]
mod tests;
