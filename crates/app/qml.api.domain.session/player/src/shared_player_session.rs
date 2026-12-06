use std::sync::Arc;

use domain_session_player_contracts::PlayerSession;
use session_state::{queue_edited, record_play, save, set_now_playing, set_volume, volume};
use session_state_contracts::Save;

use crate::contracts::CurrentRowNotice;

/// The player's session, over the state the whole UI shares.
///
/// Everything but the queue pane's notice is `domain-session-bench-library-player-preferences-queue-startup-window-layout`'s own
/// state; the notice is the one thing that lives in another slice's bridge, so
/// it comes in through [`CurrentRowNotice`].
pub struct SharedPlayerSession {
    notice: Arc<dyn CurrentRowNotice>,
}

impl SharedPlayerSession {
    pub fn new(notice: Arc<dyn CurrentRowNotice>) -> Self {
        Self { notice }
    }
}

impl PlayerSession for SharedPlayerSession {
    fn volume(&self) -> (f64, bool) {
        volume()
    }

    fn set_volume(&self, level: f64, muted: bool) {
        set_volume(level, muted);
    }

    fn save(&self, what: Save) {
        save(what);
    }

    fn queue_edited(&self) {
        queue_edited();
    }

    fn track_changed(&self, track_id: Option<i64>) {
        save(Save::TrackChanged);
        if let Some(track_id) = track_id {
            record_play(track_id);
        }
    }

    fn set_now_playing(&self, track_id: Option<i64>) {
        set_now_playing(track_id);
    }

    fn current_row_changed(&self, row: Option<usize>) {
        self.notice.row_changed(row);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct Recorder(Mutex<Vec<Option<usize>>>);

    impl CurrentRowNotice for Recorder {
        fn row_changed(&self, row: Option<usize>) {
            self.0.lock().unwrap().push(row);
        }
    }

    fn session() -> (SharedPlayerSession, Arc<Recorder>) {
        let recorder = Arc::new(Recorder::default());
        (
            SharedPlayerSession::new(Arc::clone(&recorder) as Arc<dyn CurrentRowNotice>),
            recorder,
        )
    }

    #[test]
    fn the_queue_pane_hears_the_row_it_is_given() {
        let (session, recorder) = session();
        session.current_row_changed(Some(4));
        session.current_row_changed(None);
        assert_eq!(*recorder.0.lock().unwrap(), [Some(4), None]);
    }

    #[test]
    fn the_volume_is_read_back_as_it_was_set() {
        let (session, _) = session();
        session.set_volume(0.3, true);
        assert_eq!(session.volume(), (0.3, true));
    }

    #[test]
    fn the_session_can_be_shared_across_threads() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<SharedPlayerSession>();
    }
}
