use std::sync::{Mutex, MutexGuard, PoisonError};

use api_player_contracts::{
    CurrentTrack, NowPlayingView, Outgoing, PlaybackUpdate, PlayerApi, PlayerState,
};
use domain_data_player_contracts::{InsertAt, PlaybackState, PlayerSource, TransportStatus};
use domain_player_contracts::{NowPlaying, PlayerDomain, Selection, Source, Volume};
use domain_session_player_contracts::{PlayerSession, Save};

/// The Player API, wired to its domain, session, and source ports.
pub struct Player {
    domain: Box<dyn PlayerDomain>,
    session: Box<dyn PlayerSession>,
    source: Box<dyn PlayerSource>,
    /// What the last status reported, so a repeat or a stop is told apart
    /// from a seek within the same entry.
    played: Mutex<Played>,
}

/// The entry the output played at the last poll, and how often it started.
#[derive(Debug, Default)]
struct Played {
    entry: Option<u64>,
    playthrough: u64,
}

impl Player {
    pub fn new(
        domain: Box<dyn PlayerDomain>,
        session: Box<dyn PlayerSession>,
        source: Box<dyn PlayerSource>,
    ) -> Self {
        Self {
            domain,
            session,
            source,
            played: Mutex::default(),
        }
    }

    fn played(&self) -> MutexGuard<'_, Played> {
        self.played.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// After an edit: save what changed, tell the queue pane, and show the
    /// current track again.
    fn edited(&self, save: Save) -> Outgoing {
        self.session.save(save);
        self.session.queue_edited();
        self.publish();
        Outgoing {
            queue_changed: true,
            ..Outgoing::default()
        }
    }

    /// The current track the views see, from the queue and the library as
    /// they are now.
    fn publish(&self) {
        let current = self.current_track();
        self.session.current_row_changed(current.queue_index);
        self.session.set_now_playing(current.track_id);
    }

    fn play_view(&self, start: usize) -> Outgoing {
        let Some(slot) = self.source.replace_view(start) else {
            return Outgoing::default();
        };
        self.session.save(Save::Queue);
        self.session.queue_edited();
        self.publish();
        Outgoing {
            play: Some(slot),
            queue_changed: true,
            ..Outgoing::default()
        }
    }

    fn play_queue_row(&self, row: usize) -> Outgoing {
        let slot = self.source.play_row(row);
        self.session.save(Save::Cursor);
        self.publish();
        Outgoing {
            play: slot,
            ..Outgoing::default()
        }
    }

    fn insert(&self, source: &str, rows: &[i32], at: InsertAt) -> Outgoing {
        let Some(selection) = self.domain.selection(source, rows) else {
            return Outgoing::default();
        };
        if !self.source.insert(&selection, at) {
            return Outgoing::default();
        }
        self.edited(Save::Queue)
    }

    fn queue_rows(rows: &[i32]) -> Selection {
        Selection::new(Source::Queue, rows.iter().copied())
    }

    fn volume(&self) -> Volume {
        let (level, muted) = self.session.volume();
        Volume { level, muted }
    }
}

impl PlayerApi for Player {
    fn play(&self, source: &str, row: i32) -> Outgoing {
        let Some(selection) = self.domain.selection(source, &[row]) else {
            return Outgoing::default();
        };
        let Some(start) = selection.first() else {
            return Outgoing::default();
        };
        match selection.source {
            Source::View => self.play_view(start),
            Source::Queue => self.play_queue_row(start),
        }
    }

    fn play_next(&self, source: &str, rows: &[i32]) -> Outgoing {
        self.insert(source, rows, InsertAt::Next)
    }

    fn add_to_queue(&self, source: &str, rows: &[i32]) -> Outgoing {
        self.insert(source, rows, InsertAt::End)
    }

    fn add_to_playlist(&self, source: &str, rows: &[i32], playlist: &str) {
        let (Some(selection), Ok(playlist)) =
            (self.domain.selection(source, rows), playlist.parse::<i64>())
        else {
            return;
        };
        let track_ids = self.source.track_ids(&selection);
        if !track_ids.is_empty() {
            self.source.add_to_playlist(playlist, &track_ids);
        }
    }

    fn track_ids(&self, source: &str, rows: &[i32]) -> Vec<i64> {
        self.domain
            .selection(source, rows)
            .map(|selection| self.source.track_ids(&selection))
            .unwrap_or_default()
    }

    fn track_id(&self, source: &str, row: i32) -> i64 {
        let Some(selection) = self.domain.selection(source, &[row]) else {
            return -1;
        };
        let Some(row) = selection.first() else {
            return -1;
        };
        self.source.track_id_at(selection.source, row).unwrap_or(-1)
    }

    fn remove_queue_rows(&self, rows: &[i32]) -> Outgoing {
        let selection = Self::queue_rows(rows);
        self.source.remove(&selection.rows);
        self.edited(Save::Queue)
    }

    fn move_queue_rows(&self, rows: &[i32], to: i32) -> Outgoing {
        let (selection, Ok(to)) = (Self::queue_rows(rows), usize::try_from(to)) else {
            return Outgoing::default();
        };
        self.source.move_to(&selection.rows, to);
        self.edited(Save::Queue)
    }

    fn clear_queue(&self) -> Outgoing {
        self.source.clear();
        let outgoing = self.edited(Save::Queue);
        Outgoing {
            stop: true,
            ..outgoing
        }
    }

    fn set_shuffle(&self, on: bool) -> Outgoing {
        self.source.set_shuffle(on);
        let outgoing = self.edited(Save::Cursor);
        Outgoing {
            regain: true,
            ..outgoing
        }
    }

    fn cycle_repeat(&self) -> Outgoing {
        let repeat = self.domain.repeat(self.source.repeat());
        self.source.set_repeat(repeat);
        self.edited(Save::Cursor)
    }

    fn toggle_pause(&self, status: &TransportStatus) -> Outgoing {
        if status.state != PlaybackState::Stopped {
            return Outgoing {
                toggle_pause: true,
                ..Outgoing::default()
            };
        }
        let Some(slot) = self.source.current_or_first_slot() else {
            return Outgoing::default();
        };
        let resume = self.source.resume_position();
        self.publish();
        Outgoing {
            play_from: Some((slot, resume)),
            ..Outgoing::default()
        }
    }

    fn seek(&self, seconds: f64) -> Outgoing {
        match self.domain.seek_to(seconds) {
            Some(target) => Outgoing {
                seek: Some(target),
                ..Outgoing::default()
            },
            None => Outgoing::default(),
        }
    }

    fn seek_by(&self, seconds: f64, position_secs: f64, duration_secs: f64) -> Outgoing {
        match self.domain.seek_by(position_secs, seconds, duration_secs) {
            Some(target) => Outgoing {
                seek: Some(target),
                ..Outgoing::default()
            },
            None => Outgoing::default(),
        }
    }

    fn set_volume(&self, level: f64) -> Outgoing {
        let mut volume = self.volume();
        volume.set_level(level);
        self.session.set_volume(volume.level, volume.muted);
        Outgoing {
            volume: Some(volume.output()),
            ..Outgoing::default()
        }
    }

    fn toggle_mute(&self) -> Outgoing {
        let mut volume = self.volume();
        volume.toggle_mute();
        self.session.set_volume(volume.level, volume.muted);
        Outgoing {
            volume: Some(volume.output()),
            ..Outgoing::default()
        }
    }

    fn state(&self) -> PlayerState {
        let (level, muted) = self.session.volume();
        PlayerState {
            shuffle: self.source.shuffle(),
            repeat: self.source.repeat().index(),
            queue_index: self.source.current().map(|current| current.row),
            volume: level,
            muted,
        }
    }

    fn current_track(&self) -> CurrentTrack {
        let current = self.source.current();
        let track = current
            .and_then(|current| current.track_id)
            .and_then(|id| self.source.track(id));
        CurrentTrack {
            track_id: current.and_then(|current| current.track_id),
            queue_index: current.map(|current| current.row),
            art_id: track.as_ref().and_then(|track| track.art_id),
            view: self.domain.now_playing(track.as_ref()).map(view_of),
        }
    }

    fn queue_edited(&self) -> Outgoing {
        self.edited(Save::Queue)
    }

    fn catalog_changed(&self) -> Outgoing {
        self.publish();
        Outgoing {
            regain: self.source.refresh_gains(),
            ..Outgoing::default()
        }
    }

    fn status(&self, status: &TransportStatus) -> PlaybackUpdate {
        let changed = {
            let mut played = self.played();
            let changed = played.entry != status.entry || played.playthrough != status.playthrough;
            if changed {
                if let (Some(stopped), None) = (played.entry, status.entry) {
                    // The output stopped with nothing queued in its place:
                    // that slot starts from its beginning next time.
                    self.source.set_resume_position(stopped, 0.0);
                }
                played.entry = status.entry;
                played.playthrough = status.playthrough;
            }
            changed
        };

        let current = if changed {
            if let Some(slot) = status.entry {
                let row = self.source.set_current_slot(slot);
                self.session.track_changed(row.and_then(|row| row.track_id));
            }
            self.publish();
            Some(self.current_track())
        } else {
            None
        };

        let position_secs = match status.entry {
            Some(slot) => {
                self.source.set_resume_position(slot, status.position_secs);
                status.position_secs
            }
            None => self.source.resume_position(),
        };

        PlaybackUpdate {
            playing: status.state == PlaybackState::Playing,
            position_secs,
            duration_secs: status.duration_secs,
            current,
        }
    }
}

fn view_of(now: NowPlaying) -> NowPlayingView {
    NowPlayingView {
        track_id: now.track_id,
        title: now.title,
        artist: now.artist,
        album: now.album,
        duration_secs: now.duration_secs,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

    use domain_data_player_contracts::CurrentRow;
    use domain_player::StandardPlayerDomain;
    use domain_player_contracts::{RepeatMode, Track};

    use super::*;

    #[derive(Default)]
    struct MemorySession {
        volume: Mutex<(f64, bool)>,
        saves: Mutex<Vec<Save>>,
        queue_edits: Mutex<usize>,
        plays: Mutex<Vec<i64>>,
        now_playing: Mutex<Option<Option<i64>>>,
        current_row: Mutex<Option<Option<usize>>>,
    }

    impl MemorySession {
        fn saves(&self) -> MutexGuard<'_, Vec<Save>> {
            self.saves.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

    impl PlayerSession for MemorySession {
        fn volume(&self) -> (f64, bool) {
            *self.volume.lock().unwrap()
        }

        fn set_volume(&self, level: f64, muted: bool) {
            *self.volume.lock().unwrap() = (level, muted);
        }

        fn save(&self, save: Save) {
            self.saves().push(save);
        }

        fn queue_edited(&self) {
            *self.queue_edits.lock().unwrap() += 1;
        }

        fn track_changed(&self, track_id: Option<i64>) {
            self.saves().push(Save::TrackChanged);
            if let Some(track_id) = track_id {
                self.plays.lock().unwrap().push(track_id);
            }
        }

        fn set_now_playing(&self, track_id: Option<i64>) {
            *self.now_playing.lock().unwrap() = Some(track_id);
        }

        fn current_row_changed(&self, row: Option<usize>) {
            *self.current_row.lock().unwrap() = Some(row);
        }
    }

    #[derive(Default)]
    struct SourceState {
        /// The main pane's view: track ids in row order.
        view: Vec<i64>,
        tracks: Vec<Track>,
        /// The queue: (slot, track id), in play order.
        queue: Vec<(u64, i64)>,
        current: Option<usize>,
        shuffle: bool,
        repeat: RepeatMode,
        resume: f64,
        next_slot: u64,
        gains_changed: bool,
    }

    impl SourceState {
        fn with_view(track_ids: &[i64]) -> Self {
            Self {
                view: track_ids.to_vec(),
                tracks: track_ids.iter().map(|&id| track(id)).collect(),
                ..Self::default()
            }
        }

        fn track_ids_at(&self, selection: &Selection) -> Vec<i64> {
            selection
                .rows
                .iter()
                .filter_map(|&row| match selection.source {
                    Source::View => self.view.get(row).copied(),
                    Source::Queue => self.queue.get(row).map(|&(_, id)| id),
                })
                .collect()
        }

        fn push(&mut self, track_id: i64) -> u64 {
            let slot = self.next_slot;
            self.next_slot += 1;
            self.queue.push((slot, track_id));
            slot
        }
    }

    struct MemorySource {
        state: Mutex<SourceState>,
        playlists: Mutex<Vec<(i64, Vec<i64>)>>,
    }

    impl MemorySource {
        fn with_view(track_ids: &[i64]) -> Self {
            Self {
                state: Mutex::new(SourceState::with_view(track_ids)),
                playlists: Mutex::default(),
            }
        }

        fn state(&self) -> MutexGuard<'_, SourceState> {
            self.state.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }

    fn track(id: i64) -> Track {
        Track {
            id,
            title: format!("Track {id}"),
            artist: Some(format!("Artist {id}")),
            album: format!("Album {id}"),
            duration_ms: 60_000,
            art_id: Some(id + 100),
        }
    }

    impl PlayerSource for MemorySource {
        fn replace_view(&self, start: usize) -> Option<u64> {
            let mut state = self.state();
            if state.view.is_empty() {
                return None;
            }
            state.queue.clear();
            let ids = state.view.clone();
            for id in ids {
                let _ = state.push(id);
            }
            state.current = (start < state.queue.len()).then_some(start);
            state.queue.get(start).map(|&(slot, _)| slot)
        }

        fn insert(&self, selection: &Selection, at: InsertAt) -> bool {
            let ids = self.state().track_ids_at(selection);
            let mut state = self.state();
            let at = match at {
                InsertAt::Next => state.current.map_or(0, |row| row + 1),
                InsertAt::End => state.queue.len(),
            };
            for (offset, id) in ids.into_iter().enumerate() {
                let slot = state.next_slot;
                state.next_slot += 1;
                let at = (at + offset).min(state.queue.len());
                state.queue.insert(at, (slot, id));
            }
            true
        }

        fn remove(&self, rows: &[usize]) {
            let mut state = self.state();
            let current = state.current.unwrap_or(0);
            let before = rows.iter().filter(|&&row| row < current).count();
            for &row in rows.iter().rev() {
                if row < state.queue.len() {
                    state.queue.remove(row);
                }
            }
            state.current = state
                .current
                .map(|row| row - before.min(row))
                .filter(|&row| row < state.queue.len());
        }

        fn move_to(&self, rows: &[usize], to: usize) {
            let mut state = self.state();
            let moving: Vec<(u64, i64)> = rows
                .iter()
                .filter_map(|&row| state.queue.get(row).copied())
                .collect();
            for &row in rows.iter().rev() {
                if row < state.queue.len() {
                    state.queue.remove(row);
                }
            }
            let at = to.min(state.queue.len());
            state.queue.splice(at..at, moving);
            state.current = state.current.filter(|&row| row < state.queue.len());
        }

        fn clear(&self) {
            let mut state = self.state();
            state.queue.clear();
            state.current = None;
        }

        fn play_row(&self, row: usize) -> Option<u64> {
            let mut state = self.state();
            let slot = state.queue.get(row)?.0;
            state.current = Some(row);
            Some(slot)
        }

        fn set_current_slot(&self, slot: u64) -> Option<CurrentRow> {
            let mut state = self.state();
            let row = state.queue.iter().position(|&(s, _)| s == slot)?;
            state.current = Some(row);
            let (slot, track_id) = state.queue[row];
            Some(CurrentRow {
                row,
                slot,
                track_id: Some(track_id),
            })
        }

        fn current(&self) -> Option<CurrentRow> {
            let state = self.state();
            let row = state.current?;
            let (slot, track_id) = *state.queue.get(row)?;
            Some(CurrentRow {
                row,
                slot,
                track_id: Some(track_id),
            })
        }

        fn current_or_first_slot(&self) -> Option<u64> {
            let mut state = self.state();
            if state.current.is_none() && !state.queue.is_empty() {
                state.current = Some(0);
            }
            state
                .current
                .and_then(|row| state.queue.get(row).map(|&(slot, _)| slot))
        }

        fn shuffle(&self) -> bool {
            self.state().shuffle
        }

        fn set_shuffle(&self, on: bool) {
            self.state().shuffle = on;
        }

        fn repeat(&self) -> RepeatMode {
            self.state().repeat
        }

        fn set_repeat(&self, repeat: RepeatMode) {
            self.state().repeat = repeat;
        }

        fn resume_position(&self) -> f64 {
            self.state().resume
        }

        fn set_resume_position(&self, _slot: u64, seconds: f64) {
            self.state().resume = seconds;
        }

        fn track(&self, id: i64) -> Option<Track> {
            self.state()
                .tracks
                .iter()
                .find(|track| track.id == id)
                .cloned()
        }

        fn track_ids(&self, selection: &Selection) -> Vec<i64> {
            self.state().track_ids_at(selection)
        }

        fn track_id_at(&self, source: Source, row: usize) -> Option<i64> {
            let state = self.state();
            let id = match source {
                Source::View => state.view.get(row).copied(),
                Source::Queue => state.queue.get(row).map(|&(_, id)| id),
            }?;
            state
                .tracks
                .iter()
                .any(|track| track.id == id)
                .then_some(id)
        }

        fn add_to_playlist(&self, playlist: i64, track_ids: &[i64]) {
            let mut playlists = self.playlists.lock().unwrap();
            match playlists.iter_mut().find(|(id, _)| *id == playlist) {
                Some((_, ids)) => ids.extend_from_slice(track_ids),
                None => playlists.push((playlist, track_ids.to_vec())),
            }
        }

        fn refresh_gains(&self) -> bool {
            let mut state = self.state();
            std::mem::take(&mut state.gains_changed)
        }
    }

    fn player() -> (Player, Arc<MemorySession>, Arc<MemorySource>) {
        let session = Arc::new(MemorySession::default());
        let source = Arc::new(MemorySource::with_view(&[10, 11, 12]));
        (
            Player::new(
                Box::new(StandardPlayerDomain),
                Box::new(SharedSession(Arc::clone(&session))),
                Box::new(SharedSource(Arc::clone(&source))),
            ),
            session,
            source,
        )
    }

    /// Lets the tests read the fake after the API took it.
    struct SharedSession(Arc<MemorySession>);

    impl PlayerSession for SharedSession {
        fn volume(&self) -> (f64, bool) {
            self.0.volume()
        }

        fn set_volume(&self, level: f64, muted: bool) {
            self.0.set_volume(level, muted);
        }

        fn save(&self, save: Save) {
            self.0.save(save);
        }

        fn queue_edited(&self) {
            self.0.queue_edited();
        }

        fn track_changed(&self, track_id: Option<i64>) {
            self.0.track_changed(track_id);
        }

        fn set_now_playing(&self, track_id: Option<i64>) {
            self.0.set_now_playing(track_id);
        }

        fn current_row_changed(&self, row: Option<usize>) {
            self.0.current_row_changed(row);
        }
    }

    struct SharedSource(Arc<MemorySource>);

    impl PlayerSource for SharedSource {
        fn replace_view(&self, start: usize) -> Option<u64> {
            self.0.replace_view(start)
        }

        fn insert(&self, selection: &Selection, at: InsertAt) -> bool {
            self.0.insert(selection, at)
        }

        fn remove(&self, rows: &[usize]) {
            self.0.remove(rows);
        }

        fn move_to(&self, rows: &[usize], to: usize) {
            self.0.move_to(rows, to);
        }

        fn clear(&self) {
            self.0.clear();
        }

        fn play_row(&self, row: usize) -> Option<u64> {
            self.0.play_row(row)
        }

        fn set_current_slot(&self, slot: u64) -> Option<CurrentRow> {
            self.0.set_current_slot(slot)
        }

        fn current(&self) -> Option<CurrentRow> {
            self.0.current()
        }

        fn current_or_first_slot(&self) -> Option<u64> {
            self.0.current_or_first_slot()
        }

        fn shuffle(&self) -> bool {
            self.0.shuffle()
        }

        fn set_shuffle(&self, on: bool) {
            self.0.set_shuffle(on);
        }

        fn repeat(&self) -> RepeatMode {
            self.0.repeat()
        }

        fn set_repeat(&self, repeat: RepeatMode) {
            self.0.set_repeat(repeat);
        }

        fn resume_position(&self) -> f64 {
            self.0.resume_position()
        }

        fn set_resume_position(&self, slot: u64, seconds: f64) {
            self.0.set_resume_position(slot, seconds);
        }

        fn track(&self, id: i64) -> Option<Track> {
            self.0.track(id)
        }

        fn track_ids(&self, selection: &Selection) -> Vec<i64> {
            self.0.track_ids(selection)
        }

        fn track_id_at(&self, source: Source, row: usize) -> Option<i64> {
            self.0.track_id_at(source, row)
        }

        fn add_to_playlist(&self, playlist: i64, track_ids: &[i64]) {
            self.0.add_to_playlist(playlist, track_ids);
        }

        fn refresh_gains(&self) -> bool {
            self.0.refresh_gains()
        }
    }

    fn stopped() -> TransportStatus {
        TransportStatus {
            entry: None,
            playthrough: 0,
            state: PlaybackState::Stopped,
            position_secs: 0.0,
            duration_secs: None,
        }
    }

    fn playing(slot: u64, playthrough: u64, position_secs: f64) -> TransportStatus {
        TransportStatus {
            entry: Some(slot),
            playthrough,
            state: PlaybackState::Playing,
            position_secs,
            duration_secs: Some(60.0),
        }
    }

    #[test]
    fn playing_from_the_view_replaces_the_queue_and_starts_the_row() {
        let (player, session, source) = player();
        let outgoing = player.play("view", 1);
        assert_eq!(outgoing.play, Some(1));
        assert!(outgoing.queue_changed);
        let queue: Vec<i64> = source.state().queue.iter().map(|&(_, id)| id).collect();
        assert_eq!(queue, [10, 11, 12]);
        assert_eq!(source.current().map(|row| row.row), Some(1));
        assert_eq!(*session.saves(), [Save::Queue]);
        assert_eq!(*session.queue_edits.lock().unwrap(), 1);
        assert_eq!(*session.now_playing.lock().unwrap(), Some(Some(11)));
    }

    #[test]
    fn playing_from_the_queue_plays_that_row_and_saves_only_the_cursor() {
        let (player, session, source) = player();
        player.play("view", 0);
        session.saves.lock().unwrap().clear();
        let outgoing = player.play("queue", 2);
        assert_eq!(outgoing.play, Some(2));
        assert!(!outgoing.queue_changed);
        assert_eq!(*session.saves(), [Save::Cursor]);
        assert_eq!(source.state().queue.len(), 3);
        assert_eq!(source.current().map(|row| row.row), Some(2));
    }

    #[test]
    fn an_unknown_list_changes_nothing() {
        let (player, session, source) = player();
        assert_eq!(player.play("playlist", 0), Outgoing::default());
        assert!(source.state().queue.is_empty());
        assert!(session.saves().is_empty());
    }

    #[test]
    fn play_next_inserts_after_the_current_track() {
        let (player, _session, source) = player();
        player.play("view", 1);
        player.play_next("view", &[2]);
        let queue: Vec<i64> = source.state().queue.iter().map(|&(_, id)| id).collect();
        assert_eq!(queue, [10, 11, 12, 12]);
    }

    #[test]
    fn add_to_queue_appends() {
        let (player, _session, source) = player();
        player.play("view", 0);
        player.add_to_queue("view", &[0, 2]);
        let queue: Vec<i64> = source.state().queue.iter().map(|&(_, id)| id).collect();
        assert_eq!(queue, [10, 11, 12, 10, 12]);
    }

    #[test]
    fn removing_queue_rows_saves_the_queue_and_publishes_the_row_that_took_its_place() {
        let (player, session, source) = player();
        player.play("view", 1);
        let outgoing = player.remove_queue_rows(&[0]);
        assert!(outgoing.queue_changed);
        let queue: Vec<i64> = source.state().queue.iter().map(|&(_, id)| id).collect();
        assert_eq!(queue, [11, 12]);
        assert_eq!(*session.saves(), [Save::Queue, Save::Queue]);
        assert_eq!(*session.current_row.lock().unwrap(), Some(Some(0)));
    }

    #[test]
    fn moving_queue_rows_saves_the_queue() {
        let (player, session, source) = player();
        player.play("view", 0);
        session.saves.lock().unwrap().clear();
        player.move_queue_rows(&[2], 0);
        let queue: Vec<i64> = source.state().queue.iter().map(|&(_, id)| id).collect();
        assert_eq!(queue, [12, 10, 11]);
        assert_eq!(*session.saves(), [Save::Queue]);
    }

    #[test]
    fn clearing_stops_playback_and_publishes_nothing() {
        let (player, session, source) = player();
        player.play("view", 0);
        let outgoing = player.clear_queue();
        assert!(outgoing.stop);
        assert!(outgoing.queue_changed);
        assert!(source.state().queue.is_empty());
        assert_eq!(*session.now_playing.lock().unwrap(), Some(None));
    }

    #[test]
    fn shuffle_saves_the_cursor_and_asks_for_the_gain_again() {
        let (player, session, source) = player();
        let outgoing = player.set_shuffle(true);
        assert!(outgoing.regain);
        assert!(outgoing.queue_changed);
        assert!(source.state().shuffle);
        assert_eq!(*session.saves(), [Save::Cursor]);
    }

    #[test]
    fn repeat_steps_off_all_one_and_off() {
        let (player, session, _source) = player();
        assert_eq!(player.state().repeat, 0);
        player.cycle_repeat();
        assert_eq!(player.state().repeat, 1);
        player.cycle_repeat();
        assert_eq!(player.state().repeat, 2);
        player.cycle_repeat();
        assert_eq!(player.state().repeat, 0);
        assert_eq!(*session.saves(), [Save::Cursor, Save::Cursor, Save::Cursor]);
    }

    #[test]
    fn a_level_is_clamped_and_unmutes() {
        let (player, session, _source) = player();
        session.set_volume(0.4, true);
        let outgoing = player.set_volume(1.5);
        assert_eq!(outgoing.volume, Some(1.0));
        assert_eq!(session.volume(), (1.0, false));
        let outgoing = player.set_volume(f64::NAN);
        assert_eq!(outgoing.volume, Some(1.0));
        assert_eq!(session.volume(), (1.0, false));
    }

    #[test]
    fn muting_silences_the_output_level_and_keeps_the_level() {
        let (player, session, _source) = player();
        session.set_volume(0.6, false);
        assert_eq!(player.toggle_mute().volume, Some(0.0));
        assert_eq!(session.volume(), (0.6, true));
        assert_eq!(player.toggle_mute().volume, Some(0.6));
        assert_eq!(session.volume(), (0.6, false));
    }

    #[test]
    fn seeks_are_clamped_and_something_that_is_not_a_number_is_ignored() {
        let (player, _session, _source) = player();
        assert_eq!(player.seek(-5.0).seek, Some(0.0));
        assert_eq!(player.seek(f64::NAN).seek, None);
        assert_eq!(player.seek_by(30.0, 40.0, 60.0).seek, Some(60.0));
        assert_eq!(player.seek_by(-30.0, 10.0, 60.0).seek, Some(0.0));
    }

    #[test]
    fn pausing_a_live_output_toggles_it() {
        let (player, _session, _source) = player();
        let outgoing = player.toggle_pause(&playing(0, 2, 3.0));
        assert!(outgoing.toggle_pause);
        assert_eq!(outgoing.play_from, None);
    }

    #[test]
    fn starting_a_stopped_output_goes_on_from_the_current_row() {
        let (player, session, source) = player();
        player.play("view", 1);
        source.state().resume = 12.5;
        session.saves.lock().unwrap().clear();
        let outgoing = player.toggle_pause(&stopped());
        assert_eq!(outgoing.play_from, Some((1, 12.5)));
        assert!(session.saves().is_empty());
    }

    #[test]
    fn a_new_track_is_saved_counted_and_published() {
        let (player, session, _source) = player();
        player.play("view", 0);
        session.saves.lock().unwrap().clear();
        let update = player.status(&playing(1, 1, 2.0));
        let current = update.current.expect("the track moved");
        assert_eq!(current.track_id, Some(11));
        assert_eq!(current.queue_index, Some(1));
        assert_eq!(current.art_id, Some(111));
        assert_eq!(
            current.view.map(|view| view.title),
            Some("Track 11".to_owned())
        );
        assert_eq!(*session.saves(), [Save::TrackChanged]);
        assert_eq!(*session.plays.lock().unwrap(), [11]);
        assert_eq!(update.position_secs, 2.0);
        assert!(update.playing);
    }

    #[test]
    fn the_same_entry_is_not_counted_twice() {
        let (player, session, _source) = player();
        player.play("view", 0);
        player.status(&playing(1, 1, 2.0));
        session.saves.lock().unwrap().clear();
        let update = player.status(&playing(1, 1, 2.5));
        assert_eq!(update.current, None);
        assert!(session.saves().is_empty());
        assert_eq!(update.position_secs, 2.5);
    }

    #[test]
    fn a_repeat_counts_as_the_same_track_playing_again() {
        let (player, session, _source) = player();
        player.play("view", 0);
        player.status(&playing(1, 1, 2.0));
        session.saves.lock().unwrap().clear();
        let update = player.status(&playing(1, 4, 0.0));
        assert!(update.current.is_some());
        assert_eq!(*session.plays.lock().unwrap(), [11, 11]);
    }

    #[test]
    fn stopping_puts_the_slot_back_at_its_start() {
        let (player, _session, source) = player();
        player.play("view", 0);
        player.status(&playing(1, 1, 30.0));
        player.status(&stopped());
        assert_eq!(source.state().resume, 0.0);
    }

    #[test]
    fn the_current_track_is_the_queue_row_and_what_the_library_knows_of_it() {
        let (player, _session, source) = player();
        player.play("view", 2);
        let current = player.current_track();
        assert_eq!(current.track_id, Some(12));
        assert_eq!(current.queue_index, Some(2));
        assert_eq!(current.art_id, Some(112));
        assert_eq!(
            current.view.map(|view| view.artist),
            Some("Artist 12".to_owned())
        );
        // A track the library dropped keeps its row and its id, with nothing
        // to show but its slot.
        source.state().tracks.clear();
        let current = player.current_track();
        assert_eq!(current.track_id, Some(12));
        assert_eq!(current.view, None);
        assert_eq!(current.art_id, None);
    }

    #[test]
    fn track_ids_follow_the_named_rows() {
        let (player, _session, _source) = player();
        assert_eq!(player.track_ids("view", &[2, 0]), [10, 12]);
        player.play("view", 0);
        assert_eq!(player.track_ids("queue", &[1, 2]), [11, 12]);
        assert_eq!(player.track_id("view", 1), 11);
        assert_eq!(player.track_id("view", 9), -1);
        assert_eq!(player.track_id("nope", 0), -1);
    }

    #[test]
    fn add_to_playlist_appends_the_selected_ids() {
        let (player, _session, source) = player();
        player.add_to_playlist("view", &[0, 2], "7");
        assert_eq!(*source.playlists.lock().unwrap(), [(7, vec![10, 12])]);
        // An id that is not a playlist id does nothing.
        player.add_to_playlist("view", &[0], "not an id");
        assert_eq!(source.playlists.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_library_reload_publishes_again_and_reasks_for_gains_only_when_they_changed() {
        let (player, session, source) = player();
        player.play("view", 0);
        assert!(!player.catalog_changed().regain);
        source.state().gains_changed = true;
        assert!(player.catalog_changed().regain);
        assert_eq!(*session.now_playing.lock().unwrap(), Some(Some(10)));
    }

    #[test]
    fn the_queue_edited_outside_counts_as_a_queue_save() {
        let (player, session, _source) = player();
        let outgoing = player.queue_edited();
        assert!(outgoing.queue_changed);
        assert_eq!(*session.saves(), [Save::Queue]);
        assert_eq!(*session.queue_edits.lock().unwrap(), 1);
    }
}
