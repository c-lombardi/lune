use std::collections::HashMap;

use domain_queue_contracts::{QueueDomain, QueueRow, QueueSnapshot, QueueView, RowState};

/// What a queued slot shows when the library no longer has its track at
/// all: the queue keeps the slot, so the pane has to say something.
const GONE_TITLE: &str = "(missing)";

/// The queue pane's rows, resolved against the library the data layer
/// reports.
pub struct StandardQueueDomain;

impl QueueDomain for StandardQueueDomain {
    fn view(&self, snapshot: &QueueSnapshot, current: Option<usize>) -> QueueView {
        let tracks: HashMap<i64, &domain_queue_contracts::QueuedTrack> = snapshot
            .tracks
            .iter()
            .map(|track| (track.track_id, track))
            .collect();
        let missing: HashMap<i64, &domain_queue_contracts::MissingQueuedTrack> = snapshot
            .missing
            .iter()
            .map(|track| (track.track_id, track))
            .collect();
        let mut total_ms = 0_u64;
        let rows: Vec<QueueRow> = snapshot
            .ids
            .iter()
            .map(|&track_id| {
                if let Some(track) = tracks.get(&track_id) {
                    total_ms = total_ms.saturating_add(track.duration_ms);
                    QueueRow {
                        track_id,
                        title: track.title.clone(),
                        artist: track.artist.clone(),
                        duration_ms: Some(track.duration_ms),
                        art_id: track.art_id,
                        state: RowState::Listed,
                    }
                } else if let Some(track) = missing.get(&track_id) {
                    QueueRow {
                        track_id,
                        title: track.title.clone(),
                        artist: track.artist.clone(),
                        duration_ms: None,
                        art_id: None,
                        state: RowState::Missing,
                    }
                } else {
                    QueueRow {
                        track_id,
                        title: GONE_TITLE.to_owned(),
                        artist: None,
                        duration_ms: None,
                        art_id: None,
                        state: RowState::Removed,
                    }
                }
            })
            .collect();
        let current = current.filter(|&row| row < rows.len());
        QueueView {
            rows,
            total_ms,
            current,
        }
    }
}

#[cfg(test)]
mod tests {
    use domain_queue_contracts::{MissingQueuedTrack, QueuedTrack};

    use super::*;

    fn track(track_id: i64, duration_ms: u64, art_id: Option<i64>) -> QueuedTrack {
        QueuedTrack {
            track_id,
            title: format!("Track {track_id}"),
            artist: Some(format!("Artist {track_id}")),
            duration_ms,
            art_id,
        }
    }

    fn missing(track_id: i64) -> MissingQueuedTrack {
        MissingQueuedTrack {
            track_id,
            title: format!("Gone {track_id}"),
            artist: None,
        }
    }

    #[test]
    fn rows_keep_the_queue_order_including_repeats() {
        let snapshot = QueueSnapshot {
            ids: vec![2, 1, 2],
            tracks: vec![track(1, 10, None), track(2, 20, None)],
            missing: vec![],
        };
        let view = StandardQueueDomain.view(&snapshot, None);
        let titles: Vec<&str> = view.rows.iter().map(|row| row.title.as_str()).collect();
        assert_eq!(titles, ["Track 2", "Track 1", "Track 2"]);
    }

    #[test]
    fn listed_rows_carry_their_metadata_and_add_up() {
        let snapshot = QueueSnapshot {
            ids: vec![1, 2],
            tracks: vec![track(1, 1000, Some(7)), track(2, 2500, None)],
            missing: vec![],
        };
        let view = StandardQueueDomain.view(&snapshot, None);
        assert_eq!(view.total_ms, 3500);
        assert_eq!(view.rows[0].duration_ms, Some(1000));
        assert_eq!(view.rows[0].art_id, Some(7));
        assert_eq!(view.rows[0].state, RowState::Listed);
    }

    #[test]
    fn a_missing_file_keeps_its_title_but_not_its_length() {
        let snapshot = QueueSnapshot {
            ids: vec![3],
            tracks: vec![],
            missing: vec![missing(3)],
        };
        let view = StandardQueueDomain.view(&snapshot, None);
        assert_eq!(view.rows[0].title, "Gone 3");
        assert_eq!(view.rows[0].duration_ms, None);
        assert_eq!(view.rows[0].state, RowState::Missing);
        assert_eq!(view.total_ms, 0);
    }

    #[test]
    fn a_track_the_library_dropped_keeps_its_slot() {
        let snapshot = QueueSnapshot {
            ids: vec![9],
            tracks: vec![track(1, 10, None)],
            missing: vec![],
        };
        let view = StandardQueueDomain.view(&snapshot, None);
        assert_eq!(view.rows[0].title, "(missing)");
        assert_eq!(view.rows[0].state, RowState::Removed);
        assert_eq!(view.total_ms, 0);
    }

    #[test]
    fn the_current_row_is_kept_only_while_it_is_a_row() {
        let snapshot = QueueSnapshot {
            ids: vec![1, 2],
            tracks: vec![track(1, 10, None), track(2, 10, None)],
            missing: vec![],
        };
        assert_eq!(
            StandardQueueDomain.view(&snapshot, Some(1)).current,
            Some(1)
        );
        assert_eq!(StandardQueueDomain.view(&snapshot, Some(2)).current, None);
    }

    #[test]
    fn an_empty_queue_shows_nothing() {
        let view = StandardQueueDomain.view(&QueueSnapshot::default(), None);
        assert_eq!(view, QueueView::default());
    }
}
