//! The Player's composition root: the QObject's own state, the ports the
//! slice reads (the queue and library, the queue pane's notice, and the audio
//! output), and the Qt-side pieces only this object has — opening and closing
//! the output, polling it, media keys, and covers.
//!
//! The orchestration lives in `qml.api/player`: this module asks the API what
//! a QML call means and copies what it reads back into the QObject's
//! properties. The queue and catalog shaping is
//! `qml.api.domain.data/player`'s, over the small [`PlayerData`] port below;
//! the order of the [`Outgoing`] instructions is the contract's, and this
//! module only carries each one out through the audio output.

mod opening;
mod ticker;

use std::pin::Pin;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use api_player::Player as ApiPlayer;
use api_player_contracts::{
    AudioOutput, CurrentTrack, Outgoing, PlaybackUpdate, PlayerApi, PlayerState,
};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QList, QString, QUrl};
use domain_data_player::{PlayerData, QueueState, SessionPlayer};
use domain_data_player_contracts::{
    CurrentRow, PlaybackState as SlicePlaybackState, TransportStatus,
};
use domain_player::StandardPlayerDomain;
use domain_session_player::{CurrentRowNotice, SharedPlayerSession};
use engine_contracts::{
    AudioPlayer, EntryId, OutputKind, PlaybackState, PlayerConfig, Result, Status,
};
use lune_core::{ListId, ListTrack, Queue, SlotId, TrackRef};
use lune_engine::Player;

use self::opening::{Finished, Opening, Resume, resume_from};
use crate::data::covers;
use crate::data::platform::media_controls::{
    self, MediaCommand, MediaControls, NowPlaying, Playback,
};
use crate::preferences::api::with_store;
use crate::qml::player::qobject;
use crate::qml::property::set;
use crate::session::{self, Change};
use library_player_preferences_queue_track_properties_format as format;

pub struct PlayerRust {
    pub(crate) available: bool,
    pub(crate) playing: bool,
    pub(crate) has_track: bool,
    pub(crate) position: f64,
    pub(crate) duration: f64,
    pub(crate) title: QString,
    pub(crate) artist: QString,
    pub(crate) album: QString,
    pub(crate) cover: QUrl,
    pub(crate) current_track_id: i64,
    pub(crate) queue_index: i32,
    pub(crate) shuffle: bool,
    pub(crate) repeat: i32,
    pub(crate) volume: f64,
    pub(crate) muted: bool,
    player: Option<Box<dyn AudioPlayer>>,
    closing: Vec<JoinHandle<()>>,
    opening: Opening,
    playing_entry: Option<EntryId>,
    playthrough: u64,
    cover_id: Option<i64>,
    /// Media keys and the OS Now Playing display.
    media: Option<Box<dyn MediaControls>>,
    /// What the OS was last told, to send only changes.
    media_now: NowPlaying,
    media_state: Option<PlaybackState>,
    /// Polled more often while playing, so the position moves smoothly.
    poll_fast: Arc<AtomicBool>,
}

impl Default for PlayerRust {
    fn default() -> Self {
        let (volume, muted) = session::volume();
        Self {
            available: false,
            playing: false,
            has_track: false,
            position: 0.0,
            duration: 0.0,
            title: QString::default(),
            artist: QString::default(),
            album: QString::default(),
            cover: QUrl::default(),
            current_track_id: -1,
            queue_index: -1,
            shuffle: false,
            repeat: 0,
            volume,
            muted,
            player: None,
            closing: Vec::new(),
            opening: Opening::default(),
            playing_entry: None,
            playthrough: 0,
            cover_id: None,
            media: None,
            media_now: NowPlaying::default(),
            media_state: None,
            poll_fast: Arc::default(),
        }
    }
}

impl PlayerRust {
    /// If it can't close in the background, it closes here.
    fn close(&mut self, player: Box<dyn AudioPlayer>) {
        self.closing.extend(close(player));
    }
}

impl Drop for PlayerRust {
    /// The app is quitting: it doesn't wait for the output to close.
    fn drop(&mut self) {
        if let Some(player) = self.player.take() {
            drop(close(player));
        }
    }
}

/// Drops `player` on its own thread, never on the UI thread: dropping one
/// waits for its output thread, which waits for the sound server, and that
/// may have stopped answering.
fn close(player: Box<dyn AudioPlayer>) -> Option<JoinHandle<()>> {
    std::thread::Builder::new()
        .name("lune-output-close".into())
        .spawn(move || drop(player))
        .inspect_err(
            |err| tracing::warn!(%err, "could not close the audio output in the background"),
        )
        .ok()
}

static API: OnceLock<ApiPlayer> = OnceLock::new();

/// The player's API, built once, on first use: the rules are the standard
/// ones, the data shapes the session state's queue and library, and the
/// session port saves and publishes what it decides.
fn api() -> &'static ApiPlayer {
    API.get_or_init(|| {
        ApiPlayer::new(
            Box::new(StandardPlayerDomain),
            Box::new(SharedPlayerSession::new(Arc::new(QueuePaneNotice))),
            Box::new(SessionPlayer::new(Arc::new(SessionPlayerData))),
        )
    })
}

/// The queue's API object, as the player's session tells it which row is
/// playing.
struct QueuePaneNotice;

impl CurrentRowNotice for QueuePaneNotice {
    fn row_changed(&self, row: Option<usize>) {
        crate::queue::api::current_changed(row);
    }
}

/// The session state's queue and library, as the player's data reads and
/// edits them: the main pane's view, the library that resolves it, and the
/// queue the decoder thread plays.
struct SessionPlayerData;

impl PlayerData for SessionPlayerData {
    fn view(&self) -> Option<Vec<TrackRef>> {
        let catalog = session::catalog()?;
        Some(
            session::view()
                .tracks
                .iter()
                .filter_map(|&index| catalog.track(index))
                .map(|track| TrackRef {
                    id: track.id,
                    path: track.path.clone(),
                    replaygain: track.replaygain,
                })
                .collect(),
        )
    }

    fn track(&self, id: i64) -> Option<ListTrack> {
        session::catalog()?.by_id(id).cloned()
    }

    fn queue(&self) -> Queue {
        session::lock_queue().clone()
    }

    fn state(&self) -> QueueState {
        let queue = session::lock_queue();
        let current = queue.current_index().and_then(|row| {
            let item = queue.items().get(row)?;
            Some(CurrentRow {
                row,
                slot: item.slot.0,
                track_id: Some(item.track_id),
            })
        });
        QueueState {
            current,
            shuffle: queue.shuffle(),
            repeat: queue.repeat(),
            resume_secs: queue.resume_position().as_secs_f64(),
        }
    }

    fn edit_queue(&self, edit: &mut dyn FnMut(&mut Queue)) {
        edit(&mut session::lock_queue());
    }

    fn add_to_playlist(&self, playlist: i64, track_ids: &[i64]) {
        let Ok(playlist) = playlist.to_string().parse::<ListId>() else {
            return;
        };
        session::edit_playlists(|playlists| {
            if let Some(playlist) = playlists.iter_mut().find(|p| p.id == playlist) {
                playlist.track_ids.extend_from_slice(track_ids);
            }
        });
    }
}

/// The bridge's audio output, as the contract's [`Outgoing::apply`] drives
/// it: the engine when one is open, and the output that is still opening for
/// a seek.
struct Output<'a>(Pin<&'a mut qobject::Player>);

impl AudioOutput for Output<'_> {
    fn play(&mut self, slot: u64) {
        let player = Pin::as_mut(&mut self.0);
        if let (Some(entry), Some(engine)) = (session::entry_of(SlotId(slot)), &player.player) {
            log_err(engine.play(entry));
        }
    }

    fn play_from(&mut self, slot: u64, seconds: f64) {
        let player = Pin::as_mut(&mut self.0);
        if let (Some(entry), Some(engine)) = (session::entry_of(SlotId(slot)), &player.player) {
            log_err(engine.play_from(entry, Duration::from_secs_f64(seconds)));
        }
    }

    fn stop(&mut self) {
        let player = Pin::as_mut(&mut self.0);
        if let Some(engine) = &player.player {
            log_err(engine.stop());
        }
    }

    fn toggle_pause(&mut self) {
        let player = Pin::as_mut(&mut self.0);
        if let Some(engine) = &player.player {
            engine.toggle_pause();
        }
    }

    fn queue_changed(&mut self) {
        let player = Pin::as_mut(&mut self.0);
        if let Some(engine) = &player.player {
            log_err(engine.queue_changed());
        }
    }

    fn regain(&mut self) {
        let player = Pin::as_mut(&mut self.0);
        if let Some(engine) = &player.player {
            log_err(engine.regain());
        }
    }

    fn seek(&mut self, seconds: f64) {
        let target = Duration::from_secs_f64(seconds);
        let mut player = Pin::as_mut(&mut self.0);
        if let Some(engine) = &player.player {
            log_err(engine.seek(target));
            let state = engine.status().state;
            player.as_mut().report_playback(state, target);
        } else {
            player.as_mut().rust_mut().opening.seek_resume(target);
        }
    }

    fn set_volume(&mut self, level: f64) {
        let mut player = Pin::as_mut(&mut self.0);
        if let Some(engine) = &player.player {
            engine.set_volume(level as f32);
        }
        if let Some(media) = &mut player.as_mut().rust_mut().media {
            media.set_volume(level);
        }
    }
}

/// The engine's status, as the slice reads it.
fn transport_status(status: &Status) -> TransportStatus {
    TransportStatus {
        entry: status.entry.map(|EntryId(slot)| slot),
        playthrough: status.playthrough,
        state: match status.state {
            PlaybackState::Stopped => SlicePlaybackState::Stopped,
            PlaybackState::Paused => SlicePlaybackState::Paused,
            PlaybackState::Playing => SlicePlaybackState::Playing,
        },
        position_secs: status.position.as_secs_f64(),
        duration_secs: status.duration.map(|duration| duration.as_secs_f64()),
    }
}

impl cxx_qt::Initialize for qobject::Player {
    fn initialize(mut self: Pin<&mut Self>) {
        apply_gain_source();
        self.as_mut().open_output(None);
        let fast = Arc::clone(&self.poll_fast);
        let interval = move || {
            if fast.load(Ordering::Relaxed) {
                POLL_PLAYING
            } else {
                POLL_STOPPED
            }
        };
        // Also reconnects a lost output, so it runs while stopped too.
        if let Err(err) = ticker::every(self.qt_thread(), interval, Self::poll) {
            session::report_error(&format!("Playback can't be followed: {err}"));
        }
        covers::on_ready(self.qt_thread(), Self::cover_ready);
        // Created on the Qt (main) thread, as macOS requires.
        let qt_thread = self.qt_thread();
        let media = media_controls::system(move |command| {
            let _ = qt_thread.queue(move |controller| controller.media_command(command));
        });
        self.as_mut().rust_mut().media = media;
        let level = if self.muted { 0.0 } else { self.volume };
        if let Some(media) = &mut self.as_mut().rust_mut().media {
            media.set_volume(level);
        }
        session::on_change(self.qt_thread(), Change::Catalog, Self::catalog_changed);
        session::on_change(self.qt_thread(), Change::QueueForgot, |controller| {
            controller.queue_forgotten();
        });
        session::on_change(self.qt_thread(), Change::OutputDevice, Self::reopen);
        session::on_change(self.qt_thread(), Change::Gapless, |controller| {
            if let Some(player) = &controller.player {
                apply_gapless(player.as_ref());
            }
        });
        session::on_change(self.qt_thread(), Change::ReplayGain, |controller| {
            apply_gain_source();
            if let Some(player) = &controller.player {
                log_err(player.regain());
            }
        });
    }
}

fn apply_gapless(player: &dyn AudioPlayer) {
    log_err(player.set_gapless(with_store(|store| store.settings().gapless)));
}

fn apply_gain_source() {
    session::set_gain_source(with_store(|store| lune_core::gain_source(store.settings())));
}

impl qobject::Player {
    pub(crate) fn play(mut self: Pin<&mut Self>, source: &QString, row: i32) {
        let outgoing = api().play(&source.to_string(), row);
        if outgoing.play.is_some() {
            self.as_mut().forget_resume();
        }
        self.as_mut().apply(outgoing);
        self.as_mut().show_current();
    }

    pub(crate) fn play_next(mut self: Pin<&mut Self>, source: &QString, rows: &QList<i32>) {
        let rows: Vec<i32> = rows.iter().copied().collect();
        let outgoing = api().play_next(&source.to_string(), &rows);
        self.as_mut().apply(outgoing);
        self.as_mut().show_current();
    }

    pub(crate) fn add_to_queue(mut self: Pin<&mut Self>, source: &QString, rows: &QList<i32>) {
        let rows: Vec<i32> = rows.iter().copied().collect();
        let outgoing = api().add_to_queue(&source.to_string(), &rows);
        self.as_mut().apply(outgoing);
        self.as_mut().show_current();
    }

    pub(crate) fn add_to_playlist(
        self: Pin<&mut Self>,
        source: &QString,
        rows: &QList<i32>,
        playlist: &QString,
    ) {
        let rows: Vec<i32> = rows.iter().copied().collect();
        api().add_to_playlist(&source.to_string(), &rows, &playlist.to_string());
    }

    pub(crate) fn track_ids(&self, source: &QString, rows: &QList<i32>) -> QList<i64> {
        let rows: Vec<i32> = rows.iter().copied().collect();
        let mut ids = QList::<i64>::default();
        for id in api().track_ids(&source.to_string(), &rows) {
            ids.append(id);
        }
        ids
    }

    pub(crate) fn track_id(&self, source: &QString, row: i32) -> i64 {
        api().track_id(&source.to_string(), row)
    }

    pub(crate) fn remove_queue_rows(mut self: Pin<&mut Self>, rows: &QList<i32>) {
        let rows: Vec<i32> = rows.iter().copied().collect();
        let outgoing = api().remove_queue_rows(&rows);
        self.as_mut().apply(outgoing);
        self.as_mut().show_current();
    }

    pub(crate) fn move_queue_rows(mut self: Pin<&mut Self>, rows: &QList<i32>, to: i32) {
        let rows: Vec<i32> = rows.iter().copied().collect();
        let outgoing = api().move_queue_rows(&rows, to);
        self.as_mut().apply(outgoing);
        self.as_mut().show_current();
    }

    pub(crate) fn clear_queue(mut self: Pin<&mut Self>) {
        let outgoing = api().clear_queue();
        self.as_mut().forget_resume();
        self.as_mut().apply(outgoing);
        self.as_mut().show_current();
    }

    pub(crate) fn set_shuffle_from_qml(mut self: Pin<&mut Self>, on: bool) {
        let outgoing = api().set_shuffle(on);
        self.as_mut().apply(outgoing);
        self.as_mut().show_current();
    }

    pub(crate) fn cycle_repeat(mut self: Pin<&mut Self>) {
        let outgoing = api().cycle_repeat();
        self.as_mut().apply(outgoing);
        self.as_mut().show_current();
    }

    pub(crate) fn toggle_pause(mut self: Pin<&mut Self>) {
        let Some(player) = &self.player else {
            if let Some(playing) = self.as_mut().rust_mut().opening.toggle_resume() {
                set!(self, playing, playing_changed, playing);
            }
            return;
        };
        let status = transport_status(&player.status());
        let outgoing = api().toggle_pause(&status);
        self.as_mut().apply(outgoing);
        self.as_mut().show_current();
    }

    pub(crate) fn next(self: Pin<&mut Self>) {
        if let Some(player) = &self.player {
            log_err(player.next());
        }
    }

    pub(crate) fn previous(self: Pin<&mut Self>) {
        if let Some(player) = &self.player {
            log_err(player.previous());
        }
    }

    pub(crate) fn seek(mut self: Pin<&mut Self>, seconds: f64) {
        let outgoing = api().seek(seconds);
        self.as_mut().apply(outgoing);
    }

    pub(crate) fn seek_by(mut self: Pin<&mut Self>, seconds: f64) {
        let (position, duration) = self.player.as_ref().map_or((0.0, 0.0), |player| {
            let status = player.status();
            (
                status.position.as_secs_f64(),
                status
                    .duration
                    .map(|length| length.as_secs_f64())
                    .unwrap_or(0.0),
            )
        });
        let outgoing = api().seek_by(seconds, position, duration);
        self.as_mut().apply(outgoing);
    }

    pub(crate) fn set_volume_from_qml(mut self: Pin<&mut Self>, volume: f64) {
        let outgoing = api().set_volume(volume);
        self.as_mut().apply(outgoing);
        self.as_mut().show_volume();
    }

    pub(crate) fn toggle_mute(mut self: Pin<&mut Self>) {
        let outgoing = api().toggle_mute();
        self.as_mut().apply(outgoing);
        self.as_mut().show_volume();
    }

    /// Hands the API's instructions to the audio output. What each one means
    /// and the order they go in are the contract's; this only carries them
    /// out.
    fn apply(mut self: Pin<&mut Self>, outgoing: Outgoing) {
        outgoing.apply(&mut Output(self.as_mut()));
    }

    /// Copies the API's modes, row, volume, and current track into the
    /// properties QML reads.
    fn show_current(mut self: Pin<&mut Self>) {
        let state = api().state();
        set!(self, shuffle, shuffle_changed, state.shuffle);
        set!(self, repeat, repeat_changed, state.repeat);
        set!(self, volume, volume_changed, state.volume);
        set!(self, muted, muted_changed, state.muted);
        self.as_mut().show_track(api().current_track());
    }

    fn show_volume(mut self: Pin<&mut Self>) {
        let PlayerState { volume, muted, .. } = api().state();
        set!(self, volume, volume_changed, volume);
        set!(self, muted, muted_changed, muted);
    }

    /// Shows the queue's current track, whether or not it is playing.
    fn show_track(mut self: Pin<&mut Self>, current: CurrentTrack) {
        let queue_index = current
            .queue_index
            .and_then(|row| i32::try_from(row).ok())
            .unwrap_or(-1);
        set!(self, queue_index, queue_index_changed, queue_index);
        set!(
            self,
            current_track_id,
            current_track_id_changed,
            current.track_id.unwrap_or(-1)
        );
        set!(self, has_track, has_track_changed, current.view.is_some());
        let (title, artist, album) = match &current.view {
            Some(view) => (
                QString::from(view.title.as_str()),
                QString::from(view.artist.as_str()),
                QString::from(view.album.as_str()),
            ),
            None => Default::default(),
        };
        set!(self, title, title_changed, title);
        set!(self, artist, artist_changed, artist);
        set!(self, album, album_changed, album);
        if let Some(view) = &current.view {
            set!(self, duration, duration_changed, view.duration_secs);
        }
        self.as_mut().rust_mut().cover_id = current.art_id;
        self.as_mut().show_cover();
    }

    pub(crate) fn clock(&self, seconds: f64) -> QString {
        QString::from(&format::clock(seconds))
    }

    fn report_playback(mut self: Pin<&mut Self>, state: PlaybackState, position: Duration) {
        self.as_mut().rust_mut().media_state = Some(state);
        if let Some(media) = &mut self.as_mut().rust_mut().media {
            media.set_playback(match state {
                PlaybackState::Stopped => Playback::Stopped,
                PlaybackState::Paused => Playback::Paused(position),
                PlaybackState::Playing => Playback::Playing(position),
            });
        }
    }

    fn media_command(mut self: Pin<&mut Self>, command: MediaCommand) {
        let state = match &self.player {
            Some(player) => Some(player.status().state),
            None => self.opening.resumes_playing().map(|playing| {
                if playing {
                    PlaybackState::Playing
                } else {
                    PlaybackState::Paused
                }
            }),
        };
        match command {
            MediaCommand::Play if state == Some(PlaybackState::Playing) => {}
            MediaCommand::Pause if state != Some(PlaybackState::Playing) => {}
            MediaCommand::Play | MediaCommand::Pause | MediaCommand::Toggle => self.toggle_pause(),
            MediaCommand::Next => self.next(),
            MediaCommand::Previous => self.previous(),
            MediaCommand::Stop => {
                self.as_mut().forget_resume();
                if let Some(player) = &self.player {
                    log_err(player.stop());
                }
            }
            MediaCommand::Seek(position) => self.seek(position.as_secs_f64()),
            MediaCommand::SeekBy(seconds) => self.seek_by(seconds),
            MediaCommand::SetVolume(volume) => self.set_volume_from_qml(volume),
        }
    }

    fn poll(mut self: Pin<&mut Self>) {
        let status = self.player.as_ref().map(|player| player.status());
        if self.opening.due(status.as_ref(), Instant::now()) {
            self.reopen();
            return;
        }
        let Some(status) = status else {
            return;
        };
        let update: PlaybackUpdate = api().status(&transport_status(&status));
        set!(self, playing, playing_changed, update.playing);
        self.poll_fast.store(update.playing, Ordering::Relaxed);
        set!(self, position, position_changed, update.position_secs);
        if let Some(duration) = update.duration_secs {
            set!(self, duration, duration_changed, duration);
        }
        if let Some(current) = update.current {
            self.as_mut().show_track(current);
        }
        // Only state changes: the OS extrapolates the position while playing.
        if self.media_state != Some(status.state) {
            self.report_playback(status.state, status.position);
        }
    }

    /// The library reloaded: show the current track again, and re-read the
    /// queued tracks' ReplayGain.
    fn catalog_changed(mut self: Pin<&mut Self>) {
        let outgoing = api().catalog_changed();
        self.as_mut().apply(outgoing);
        self.as_mut().show_current();
    }

    /// Tracks were taken out of the queue by another object: tell the engine
    /// and save it, as after the player's own edit.
    fn queue_forgotten(mut self: Pin<&mut Self>) {
        let outgoing = api().queue_edited();
        self.as_mut().apply(outgoing);
        self.as_mut().show_current();
    }

    /// Opens the output the settings choose, or the default in its place,
    /// on another thread: finding devices can take a while. The new one goes
    /// on from `resume`, or from where an earlier failed open would have.
    fn open_output(mut self: Pin<&mut Self>, resume: Option<Resume>) {
        let (preferred, gapless) = with_store(|store| {
            let settings = store.settings();
            (settings.output_device.clone(), settings.gapless)
        });
        if !self
            .as_mut()
            .rust_mut()
            .opening
            .start(preferred.as_deref(), resume, Instant::now())
        {
            return;
        }
        let config = PlayerConfig {
            output: OutputKind::Device { preferred },
            gapless,
            ..PlayerConfig::default()
        };
        let closing = std::mem::take(&mut self.as_mut().rust_mut().closing);
        let qt_thread = self.qt_thread();
        let spawned = std::thread::Builder::new()
            .name("lune-output-open".into())
            .spawn(move || {
                // Some devices take one stream at a time, so the old ones go
                // first.
                for handle in closing {
                    let _ = handle.join();
                }
                let opened = Player::new(config, Arc::new(session::EngineQueue));
                // An error means the object is gone (the app is quitting).
                let _ = qt_thread.queue(move |controller| controller.opened(opened));
            });
        if let Err(err) = spawned {
            self.opened(Err(err.into()));
        }
    }

    fn opened(mut self: Pin<&mut Self>, opened: Result<Player>) {
        match self.as_mut().rust_mut().opening.finish(opened) {
            Finished::Again(opened) => {
                if let Some(player) = opened {
                    self.as_mut().rust_mut().close(Box::new(player));
                }
                self.open_output(None);
            }
            Finished::Opened(player, resume) => {
                player.set_volume(if self.muted { 0.0 } else { self.volume } as f32);
                // It may have been toggled while the output opened.
                apply_gapless(&player);
                self.as_mut().rust_mut().player = Some(Box::new(player));
                set!(self, available, available_changed, true);
                if let Some(resume) = resume {
                    self.go_on_from(resume);
                }
            }
            Finished::Failed(err, first) => {
                if first {
                    session::report_error(&format!(
                        "No sound output could be opened, so playback waits for one: {err}"
                    ));
                }
                set!(self, available, available_changed, false);
            }
        }
    }

    /// Replaces the output, after it failed or to switch devices, and goes
    /// on from the same place in the same track.
    fn reopen(mut self: Pin<&mut Self>) {
        let resume = self
            .player
            .as_ref()
            .and_then(|player| resume_from(&player.status()));
        if let Some(player) = self.as_mut().rust_mut().player.take() {
            self.as_mut().rust_mut().close(player);
        }
        // The new output starts with nothing heard, which isn't the end of
        // the track that was playing.
        self.as_mut().rust_mut().playing_entry = None;
        self.as_mut().rust_mut().playthrough = 0;
        set!(self, available, available_changed, false);
        self.open_output(resume);
    }

    fn forget_resume(mut self: Pin<&mut Self>) {
        if self.as_mut().rust_mut().opening.forget_resume() {
            set!(self, playing, playing_changed, false);
        }
    }

    fn go_on_from(self: Pin<&mut Self>, (entry, position, playing): Resume) {
        let slot = SlotId(entry.0);
        session::lock_queue().set_resume_position(slot, position);
        if playing && let (Some(item), Some(player)) = (session::entry_of(slot), &self.player) {
            log_err(player.play_from(item, position));
        }
    }

    fn cover_ready(self: Pin<&mut Self>, art_id: i64) {
        if self.cover_id == Some(art_id) {
            self.show_cover();
        }
    }

    fn show_cover(mut self: Pin<&mut Self>) {
        let path = self.cover_id.and_then(|id| covers::covers().path(id));
        let url = path
            .as_deref()
            .and_then(covers::file_url)
            .unwrap_or_default();
        set!(self, cover, cover_changed, url);
        let now = NowPlaying {
            title: self.title.to_string(),
            artist: self.artist.to_string(),
            album: self.album.to_string(),
            duration: self
                .has_track
                .then(|| Duration::from_secs_f64(self.duration.max(0.0))),
            cover: path.as_deref().and_then(media_controls::cover_url),
        };
        if now != self.media_now {
            if let Some(media) = &mut self.as_mut().rust_mut().media {
                media.set_now_playing(&now);
            }
            self.as_mut().rust_mut().media_now = now;
        }
    }
}

const POLL_PLAYING: Duration = Duration::from_millis(100);
const POLL_STOPPED: Duration = Duration::from_millis(250);

fn log_err(result: Result<()>) {
    if let Err(err) = result {
        tracing::error!(%err, "playback command failed");
    }
}
