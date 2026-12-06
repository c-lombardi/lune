use api_queue_contracts::{QueueApi, QueueListener, QueueView};
use domain_data_queue_contracts::QueueSource;
use domain_queue_contracts::{QueueDomain, RowState};
use domain_session_queue_contracts::QueueSession;

/// The Queue API, wired to its domain, session, and source ports.
pub struct Queue {
    domain: Box<dyn QueueDomain>,
    session: Box<dyn QueueSession>,
    source: Box<dyn QueueSource>,
}

impl Queue {
    pub fn new(
        domain: Box<dyn QueueDomain>,
        session: Box<dyn QueueSession>,
        source: Box<dyn QueueSource>,
    ) -> Self {
        Self {
            domain,
            session,
            source,
        }
    }
}

impl QueueApi for Queue {
    fn view(&self) -> QueueView {
        let view = self
            .domain
            .view(&self.source.snapshot(), self.session.current());
        QueueView {
            rows: view
                .rows
                .into_iter()
                .map(|row| api_queue_contracts::QueueRow {
                    title: row.title,
                    artist: row.artist,
                    duration_ms: row.duration_ms,
                    art_id: row.art_id,
                    missing: row.state == RowState::Missing,
                })
                .collect(),
            total_ms: view.total_ms,
            current: view.current,
        }
    }

    fn subscribe(&self, listener: QueueListener) {
        // Pinged from either side, the session (the player's row moved, with
        // the current one replayed at once) and the source (the queue or the
        // library changed).
        let pinged = QueueListener::clone(&listener);
        self.session
            .subscribe(std::sync::Arc::new(move |_| pinged()));
        self.source.subscribe(listener);
    }

    fn current_changed(&self, current: Option<usize>) {
        self.session.set_current(current);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use domain_data_queue_contracts::ChangedListener;
    use domain_queue::StandardQueueDomain;
    use domain_queue_contracts::{MissingQueuedTrack, QueueSnapshot, QueuedTrack};
    use domain_session_queue_contracts::SessionListener;

    use super::*;

    #[derive(Default)]
    struct MemorySession(Mutex<Option<usize>>, Mutex<Vec<SessionListener>>);

    impl QueueSession for MemorySession {
        fn current(&self) -> Option<usize> {
            *self.0.lock().unwrap()
        }

        fn set_current(&self, current: Option<usize>) {
            *self.0.lock().unwrap() = current;
            for listener in self.1.lock().unwrap().clone() {
                listener(current);
            }
        }

        fn subscribe(&self, listener: SessionListener) {
            listener(self.current());
            self.1.lock().unwrap().push(listener);
        }
    }

    #[derive(Default)]
    struct FixedSource {
        snapshot: QueueSnapshot,
        listeners: Mutex<Vec<ChangedListener>>,
    }

    impl QueueSource for FixedSource {
        fn snapshot(&self) -> QueueSnapshot {
            self.snapshot.clone()
        }

        fn subscribe(&self, listener: ChangedListener) {
            self.listeners.lock().unwrap().push(listener);
        }
    }

    fn track(track_id: i64, duration_ms: u64) -> QueuedTrack {
        QueuedTrack {
            track_id,
            title: format!("Track {track_id}"),
            artist: None,
            duration_ms,
            art_id: None,
        }
    }

    fn queue(snapshot: QueueSnapshot) -> Queue {
        Queue::new(
            Box::new(StandardQueueDomain),
            Box::new(MemorySession::default()),
            Box::new(FixedSource {
                snapshot,
                listeners: Mutex::new(Vec::new()),
            }),
        )
    }

    #[test]
    fn view_resolves_the_snapshot_and_totals_it() {
        let queue = queue(QueueSnapshot {
            ids: vec![1, 2],
            tracks: vec![track(1, 1000), track(2, 500)],
            missing: vec![],
        });
        let view = queue.view();
        assert_eq!(view.rows.len(), 2);
        assert_eq!(view.total_ms, 1500);
        assert_eq!(view.current, None);
    }

    #[test]
    fn only_missing_files_are_marked_missing() {
        let queue = queue(QueueSnapshot {
            ids: vec![1, 2, 3],
            tracks: vec![track(1, 10)],
            missing: vec![MissingQueuedTrack {
                track_id: 2,
                title: "Gone".to_owned(),
                artist: None,
            }],
        });
        let view = queue.view();
        assert!(!view.rows[0].missing);
        assert!(view.rows[1].missing);
        // Dropped from the library: a placeholder, not a pending file.
        assert_eq!(view.rows[2].title, "(missing)");
        assert!(!view.rows[2].missing);
    }

    #[test]
    fn the_reported_row_becomes_the_current_one() {
        let queue = queue(QueueSnapshot {
            ids: vec![1, 2],
            tracks: vec![track(1, 10), track(2, 10)],
            missing: vec![],
        });
        queue.current_changed(Some(1));
        assert_eq!(queue.view().current, Some(1));
        queue.current_changed(None);
        assert_eq!(queue.view().current, None);
    }

    #[test]
    fn subscribing_hears_the_row_at_once_and_every_change() {
        let queue = queue(QueueSnapshot::default());
        let heard = Arc::new(Mutex::new(0_usize));
        let counted = Arc::clone(&heard);
        queue.subscribe(Arc::new(move || *counted.lock().unwrap() += 1));
        // The replay on subscribing.
        assert_eq!(*heard.lock().unwrap(), 1);
        queue.current_changed(Some(0));
        assert_eq!(*heard.lock().unwrap(), 2);
    }

    #[test]
    fn a_library_change_reaches_the_listener_through_the_source() {
        let source = Arc::new(FixedSource::default());
        let queue = Queue::new(
            Box::new(StandardQueueDomain),
            Box::new(MemorySession::default()),
            Box::new(SharedSource(Arc::clone(&source))),
        );
        let heard = Arc::new(Mutex::new(0_usize));
        let counted = Arc::clone(&heard);
        queue.subscribe(Arc::new(move || *counted.lock().unwrap() += 1));
        for listener in source.listeners.lock().unwrap().clone() {
            listener();
        }
        assert_eq!(*heard.lock().unwrap(), 2);
    }

    /// Lets the test reach the source's listeners after handing it over.
    struct SharedSource(Arc<FixedSource>);

    impl QueueSource for SharedSource {
        fn snapshot(&self) -> QueueSnapshot {
            self.0.snapshot()
        }

        fn subscribe(&self, listener: ChangedListener) {
            self.0.subscribe(listener);
        }
    }
}
