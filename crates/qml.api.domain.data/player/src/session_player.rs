use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use domain_data_player_contracts::{CurrentRow, InsertAt, PlayerSource};
use domain_player_contracts::{RepeatMode, Selection, Source, Track};
use lune_core::{Gains, Queue, QueueItem, Repeat, SlotId, TrackRef};

use crate::contracts::PlayerData;

/// The shared session's queue, view, and library, shaped into what the
/// player's source answers.
///
/// The state behind [`PlayerData`] is UI-thread state (a thread-local), so
/// both reads and edits must be made there — which they are: the API is
/// called from the Qt thread.
pub struct SessionPlayer {
    data: Arc<dyn PlayerData>,
}

impl SessionPlayer {
    pub fn new(data: Arc<dyn PlayerData>) -> Self {
        Self { data }
    }

    /// The tracks a selection names, in its order. Rows past the end of their
    /// list are left out; `None` before the library has loaded.
    fn tracks(&self, selection: &Selection) -> Option<Vec<TrackRef>> {
        let view = self.data.view()?;
        let mut tracks = Vec::with_capacity(selection.rows.len());
        match selection.source {
            Source::View => {
                for &row in &selection.rows {
                    if let Some(track) = view.get(row) {
                        tracks.push(track.clone());
                    }
                }
            }
            Source::Queue => {
                let queue = self.data.queue();
                for &row in &selection.rows {
                    if let Some(item) = queue.items().get(row) {
                        tracks.push(item_ref(item));
                    }
                }
            }
        }
        Some(tracks)
    }
}

impl PlayerSource for SessionPlayer {
    fn replace_view(&self, start: usize) -> Option<u64> {
        let mut view = self.data.view()?;
        let mut slot = None;
        self.data.edit_queue(&mut |queue| {
            slot = queue.replace(view.drain(..), start).map(|item| item.slot.0);
        });
        slot
    }

    fn insert(&self, selection: &Selection, at: InsertAt) -> bool {
        let Some(tracks) = self.tracks(selection) else {
            return false;
        };
        let mut tracks = tracks;
        self.data.edit_queue(&mut |queue| match at {
            InsertAt::Next => queue.play_next(tracks.drain(..)),
            InsertAt::End => queue.add(tracks.drain(..)),
        });
        true
    }

    fn remove(&self, rows: &[usize]) {
        self.data.edit_queue(&mut |queue| {
            let slots = slots_at(queue, rows);
            queue.remove(&slots);
        });
    }

    fn move_to(&self, rows: &[usize], to: usize) {
        self.data.edit_queue(&mut |queue| {
            let slots = slots_at(queue, rows);
            queue.move_to(&slots, to);
        });
    }

    fn clear(&self) {
        self.data.edit_queue(&mut |queue| queue.clear());
    }

    fn play_row(&self, row: usize) -> Option<u64> {
        let mut slot = None;
        self.data.edit_queue(&mut |queue| {
            let Some(queued) = queue.items().get(row).map(|item| item.slot) else {
                return;
            };
            queue.set_current(queued);
            slot = Some(queued.0);
        });
        slot
    }

    fn set_current_slot(&self, slot: u64) -> Option<CurrentRow> {
        let mut current = None;
        self.data.edit_queue(&mut |queue| {
            queue.set_current(SlotId(slot));
            current = current_row(queue);
        });
        current
    }

    fn current(&self) -> Option<CurrentRow> {
        self.data.state().current
    }

    fn current_or_first_slot(&self) -> Option<u64> {
        let mut slot = None;
        self.data.edit_queue(&mut |queue| {
            if queue.current().is_none()
                && let Some(first) = queue.items().first().map(|item| item.slot)
            {
                queue.set_current(first);
            }
            slot = queue.current().map(|item| item.slot.0);
        });
        slot
    }

    fn shuffle(&self) -> bool {
        self.data.state().shuffle
    }

    fn set_shuffle(&self, on: bool) {
        self.data.edit_queue(&mut |queue| queue.set_shuffle(on));
    }

    fn repeat(&self) -> RepeatMode {
        RepeatMode::from_index(self.data.state().repeat.index() as i64)
    }

    fn set_repeat(&self, repeat: RepeatMode) {
        self.data.edit_queue(&mut |queue| {
            queue.set_repeat(Repeat::from_index(i64::from(repeat.index())));
        });
    }

    fn resume_position(&self) -> f64 {
        self.data.state().resume_secs
    }

    fn set_resume_position(&self, slot: u64, seconds: f64) {
        self.data.edit_queue(&mut |queue| {
            queue.set_resume_position(SlotId(slot), Duration::from_secs_f64(seconds.max(0.0)));
        });
    }

    fn track(&self, id: i64) -> Option<Track> {
        let track = self.data.track(id)?;
        Some(Track {
            id: track.id,
            title: track.title,
            artist: track.artist,
            album: track.album,
            duration_ms: track.duration_ms,
            art_id: track.art_id,
        })
    }

    fn track_ids(&self, selection: &Selection) -> Vec<i64> {
        self.tracks(selection)
            .unwrap_or_default()
            .into_iter()
            .map(|track| track.id)
            .collect()
    }

    fn track_id_at(&self, source: Source, row: usize) -> Option<i64> {
        let row = i32::try_from(row).ok()?;
        let selection = Selection::new(source, [row]);
        let id = self.tracks(&selection)?.first().map(|track| track.id)?;
        self.data.track(id).map(|track| track.id)
    }

    fn add_to_playlist(&self, playlist: i64, track_ids: &[i64]) {
        self.data.add_to_playlist(playlist, track_ids);
    }

    fn refresh_gains(&self) -> bool {
        let queue = self.data.queue();
        let gains: HashMap<i64, Gains> = queue
            .items()
            .iter()
            .filter_map(|item| {
                self.data
                    .track(item.track_id)
                    .map(|track| (item.track_id, track.replaygain))
            })
            .collect();
        let mut changed = false;
        self.data.edit_queue(&mut |queue| {
            changed = queue.refresh_gains(|id| gains.get(&id).copied());
        });
        changed
    }
}

fn item_ref(item: &QueueItem) -> TrackRef {
    TrackRef {
        id: item.track_id,
        path: item.path.clone(),
        replaygain: item.replaygain,
    }
}

/// The queue's slots at `rows`, in the queue's order.
fn slots_at(queue: &Queue, rows: &[usize]) -> Vec<SlotId> {
    rows.iter()
        .filter_map(|&row| queue.items().get(row))
        .map(|item| item.slot)
        .collect()
}

fn current_row(queue: &Queue) -> Option<CurrentRow> {
    let row = queue.current_index()?;
    let item = queue.items().get(row)?;
    Some(CurrentRow {
        row,
        slot: item.slot.0,
        track_id: Some(item.track_id),
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::Mutex;

    use lune_core::ListTrack;

    use super::*;
    use crate::contracts::QueueState;

    /// The session's state, as the app would hand it over.
    #[derive(Default)]
    struct MemoryData {
        view: Option<Vec<TrackRef>>,
        tracks: Mutex<Vec<ListTrack>>,
        queue: Mutex<Queue>,
        playlists: Mutex<Vec<(i64, Vec<i64>)>>,
    }

    impl MemoryData {
        fn queue(&self) -> Queue {
            self.queue.lock().unwrap().clone()
        }
    }

    impl PlayerData for MemoryData {
        fn view(&self) -> Option<Vec<TrackRef>> {
            self.view.clone()
        }

        fn track(&self, id: i64) -> Option<ListTrack> {
            self.tracks
                .lock()
                .unwrap()
                .iter()
                .find(|track| track.id == id)
                .cloned()
        }

        fn queue(&self) -> Queue {
            MemoryData::queue(self)
        }

        fn state(&self) -> QueueState {
            let queue = self.queue.lock().unwrap();
            QueueState {
                current: current_row(&queue),
                shuffle: queue.shuffle(),
                repeat: queue.repeat(),
                resume_secs: queue.resume_position().as_secs_f64(),
            }
        }

        fn edit_queue(&self, edit: &mut dyn FnMut(&mut Queue)) {
            edit(&mut self.queue.lock().unwrap());
        }

        fn add_to_playlist(&self, playlist: i64, track_ids: &[i64]) {
            let mut playlists = self.playlists.lock().unwrap();
            match playlists.iter_mut().find(|(id, _)| *id == playlist) {
                Some((_, ids)) => ids.extend_from_slice(track_ids),
                None => playlists.push((playlist, track_ids.to_vec())),
            }
        }
    }

    fn list_track(id: i64) -> ListTrack {
        ListTrack {
            id,
            path: PathBuf::from(format!("{id}.mp3")),
            title: format!("Track {id}"),
            artist: Some(format!("Artist {id}")),
            album: format!("Album {id}"),
            duration_ms: 1000,
            art_id: Some(id + 100),
            ..ListTrack::default()
        }
    }

    fn memory(track_ids: &[i64]) -> Arc<MemoryData> {
        let tracks: Vec<ListTrack> = track_ids.iter().map(|&id| list_track(id)).collect();
        let view = tracks
            .iter()
            .map(|track| TrackRef {
                id: track.id,
                path: track.path.clone(),
                replaygain: track.replaygain,
            })
            .collect();
        Arc::new(MemoryData {
            view: Some(view),
            tracks: Mutex::new(tracks),
            ..MemoryData::default()
        })
    }

    fn player(data: Arc<MemoryData>) -> SessionPlayer {
        SessionPlayer::new(data)
    }

    fn ids(queue: &Queue) -> Vec<i64> {
        queue.items().iter().map(|item| item.track_id).collect()
    }

    #[test]
    fn playing_the_view_queues_every_row_and_returns_the_one_to_start() {
        let data = memory(&[7, 8, 9]);
        let player = player(Arc::clone(&data));
        let slot = player.replace_view(1).unwrap();
        assert_eq!(ids(&data.queue()), [7, 8, 9]);
        let current = player.current().unwrap();
        assert_eq!(current.row, 1);
        assert_eq!(current.slot, slot);
        assert_eq!(current.track_id, Some(8));
    }

    #[test]
    fn a_view_selection_queues_the_named_rows_in_view_order() {
        let data = memory(&[7, 8, 9]);
        let player = player(Arc::clone(&data));
        // The rows arrive in any order and are queued in the view's own.
        let selection = Selection::new(Source::View, [2, 0]);
        assert!(player.insert(&selection, InsertAt::Next));
        assert_eq!(ids(&data.queue()), [7, 9]);
        assert_eq!(player.track_ids(&selection), [7, 9]);
    }

    #[test]
    fn a_queue_selection_keeps_the_queued_path_not_the_library_one() {
        let data = memory(&[7]);
        let player = SessionPlayer::new(Arc::clone(&data) as Arc<dyn PlayerData>);
        player.replace_view(0).unwrap();
        let before = data.queue().items()[0].path.clone();
        let selection = Selection::new(Source::Queue, [0]);
        assert!(player.insert(&selection, InsertAt::End));
        let queue = data.queue();
        assert_eq!(ids(&queue), [7, 7]);
        assert_eq!(queue.items()[1].path, before);
    }

    #[test]
    fn before_the_library_loads_nothing_is_queued() {
        let data = Arc::new(MemoryData::default());
        let player = player(Arc::clone(&data));
        assert_eq!(player.replace_view(0), None);
        assert!(!player.insert(&Selection::new(Source::View, [0]), InsertAt::End));
        assert!(data.queue().is_empty());
        assert_eq!(player.track_id_at(Source::View, 0), None);
    }

    #[test]
    fn playing_a_row_makes_it_current() {
        let data = memory(&[7, 8, 9]);
        let player = player(Arc::clone(&data));
        player.replace_view(0).unwrap();
        let slot = player.play_row(2).unwrap();
        let current = player.current().unwrap();
        assert_eq!(current.row, 2);
        assert_eq!(current.slot, slot);
        assert_eq!(player.play_row(9), None);
    }

    #[test]
    fn starting_with_nothing_current_lands_on_the_first_row() {
        let data = memory(&[7, 8]);
        let player = player(Arc::clone(&data));
        assert_eq!(player.current_or_first_slot(), None);
        assert!(player.insert(&Selection::new(Source::View, [1]), InsertAt::End));
        let slot = player.current_or_first_slot().unwrap();
        assert_eq!(player.current().unwrap().row, 0);
        assert_eq!(player.current().unwrap().slot, slot);
        // The second call keeps the row it made current.
        assert_eq!(player.current_or_first_slot(), Some(slot));
    }

    #[test]
    fn removing_and_moving_use_the_rows_named() {
        let data = memory(&[7, 8, 9]);
        let player = player(Arc::clone(&data));
        player.replace_view(0).unwrap();
        player.remove(&[1]);
        assert_eq!(ids(&data.queue()), [7, 9]);
        player.move_to(&[1], 0);
        assert_eq!(ids(&data.queue()), [9, 7]);
    }

    #[test]
    fn the_repeat_mode_is_the_queues_own() {
        let data = memory(&[7]);
        let player = player(Arc::clone(&data));
        assert_eq!(player.repeat(), RepeatMode::Off);
        player.set_repeat(RepeatMode::One);
        assert_eq!(player.repeat(), RepeatMode::One);
        assert_eq!(data.queue().repeat(), Repeat::One);
    }

    #[test]
    fn the_resume_position_is_read_in_seconds_and_written_back() {
        let data = memory(&[7]);
        let player = player(Arc::clone(&data));
        player.replace_view(0).unwrap();
        let slot = player.current().unwrap().slot;
        player.set_resume_position(slot, 12.5);
        assert_eq!(player.resume_position(), 12.5);
    }

    #[test]
    fn a_gain_refresh_rereads_the_library() {
        let data = memory(&[7]);
        let player = player(Arc::clone(&data));
        player.replace_view(0).unwrap();
        assert!(!player.refresh_gains());
        data.tracks.lock().unwrap()[0].replaygain = Gains {
            track_gain: Some(3.0),
            ..Gains::default()
        };
        assert!(player.refresh_gains());
        assert_eq!(data.queue().items()[0].replaygain.track_gain, Some(3.0));
    }

    #[test]
    fn a_track_id_is_only_known_when_the_library_has_the_track() {
        let data = memory(&[7, 8]);
        let player = player(Arc::clone(&data));
        assert_eq!(player.track_id_at(Source::View, 1), Some(8));
        assert_eq!(player.track_id_at(Source::View, 9), None);
        player.replace_view(0).unwrap();
        assert_eq!(player.track_id_at(Source::Queue, 0), Some(7));
    }

    #[test]
    fn a_playlist_append_goes_through_the_port() {
        let data = memory(&[7, 8]);
        let player = player(Arc::clone(&data));
        player.add_to_playlist(3, &[7, 8]);
        assert_eq!(*data.playlists.lock().unwrap(), [(3, vec![7, 8])]);
    }
}
