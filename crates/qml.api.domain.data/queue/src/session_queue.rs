use std::collections::HashSet;
use std::sync::Arc;

use domain_data_queue_contracts::{ChangedListener, QueueSource};
use domain_queue_contracts::{MissingQueuedTrack, QueueSnapshot, QueuedTrack};
use lune_core::{ListTrack, MissingTrack};

use crate::contracts::QueueData;

/// The app's queue and library, as the queue's data source: the engine's
/// queue, plus the catalog and missing tracks that resolve its ids.
///
/// The state behind [`QueueData`] is UI-thread state (a thread-local), so
/// both methods must be called there — which they are: the API is called from
/// the Qt thread.
pub struct SessionQueue {
    data: Arc<dyn QueueData>,
}

impl SessionQueue {
    pub fn new(data: Arc<dyn QueueData>) -> Self {
        Self { data }
    }
}

impl QueueSource for SessionQueue {
    fn snapshot(&self) -> QueueSnapshot {
        let ids = self.data.queue_ids();
        let wanted: HashSet<i64> = ids.iter().copied().collect();
        let tracks = queued_tracks(&*self.data, &ids);
        let missing = self
            .data
            .missing()
            .iter()
            .filter(|track| wanted.contains(&track.id))
            .map(missing_queued_track)
            .collect();
        QueueSnapshot {
            ids,
            tracks,
            missing,
        }
    }

    fn subscribe(&self, listener: ChangedListener) {
        self.data.subscribe(listener);
    }
}

/// Once per id the library knows, however often the queue repeats it.
fn queued_tracks(data: &dyn QueueData, ids: &[i64]) -> Vec<QueuedTrack> {
    let mut seen = HashSet::new();
    ids.iter()
        .filter(|id| seen.insert(**id))
        .filter_map(|&id| data.track(id))
        .map(|track| queued_track(&track))
        .collect()
}

fn queued_track(track: &ListTrack) -> QueuedTrack {
    QueuedTrack {
        track_id: track.id,
        title: track.title.clone(),
        artist: track.artist.clone(),
        duration_ms: track.duration_ms,
        art_id: track.art_id,
    }
}

fn missing_queued_track(track: &MissingTrack) -> MissingQueuedTrack {
    MissingQueuedTrack {
        track_id: track.id,
        title: track.title.clone(),
        artist: track.artist.clone(),
    }
}
