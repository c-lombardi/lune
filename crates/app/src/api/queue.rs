//! The Queue pane's composition root.
//!
//! This is the only place that knows which implementation of each port the
//! app uses: it builds the API from the domain and session crates, and the
//! data layer that reads the session state through [`QueueData`].

use std::sync::{Arc, OnceLock};

use api_queue::Queue;
use api_queue_contracts::{QueueApi, QueueListener, QueueView};
use domain_data_queue::{QueueData, SessionQueue};
use domain_data_queue_contracts::ChangedListener;
use domain_queue::StandardQueueDomain;
use domain_session_queue::SharedQueueSession;
use lune_core::{ListTrack, MissingTrack};

use crate::api::domain::session;

static QUEUE: OnceLock<Option<Queue>> = OnceLock::new();

/// Builds the queue's API once, before QML creates the model that uses it.
pub fn init() {
    let _ = QUEUE.set(Some(Queue::new(
        Box::new(StandardQueueDomain),
        Box::new(SharedQueueSession::default()),
        Box::new(SessionQueue::new(Arc::new(SessionQueueData))),
    )));
}

fn queue() -> Option<&'static Queue> {
    QUEUE.get().and_then(Option::as_ref)
}

/// The queue as it is now, with the row the player is on.
pub fn view() -> QueueView {
    queue().map_or_else(QueueView::default, |queue| queue.view())
}

/// Told whenever the rows or the current row may have changed, and once at
/// once when subscribing.
pub fn subscribe(listener: QueueListener) {
    if let Some(queue) = queue() {
        queue.subscribe(listener);
    }
}

/// The player reports the row it is on; the session remembers it and tells
/// the model.
pub fn current_changed(current: Option<usize>) {
    if let Some(queue) = queue() {
        queue.current_changed(current);
    }
}

/// The session state, as the queue's data reads it: the engine's queue, and
/// the catalog and missing tracks that resolve its ids.
struct SessionQueueData;

impl QueueData for SessionQueueData {
    fn queue_ids(&self) -> Vec<i64> {
        session::lock_queue()
            .items()
            .iter()
            .map(|item| item.track_id)
            .collect()
    }

    fn track(&self, id: i64) -> Option<ListTrack> {
        session::catalog()?.by_id(id).cloned()
    }

    fn missing(&self) -> Vec<MissingTrack> {
        session::missing().as_ref().clone()
    }

    fn subscribe(&self, listener: ChangedListener) {
        // Every input of a snapshot, so a listener that re-reads never
        // misses one of them.
        for change in [
            session::Change::Queue,
            session::Change::Catalog,
            session::Change::Missing,
        ] {
            let listener = Arc::clone(&listener);
            session::subscribe(change, move || listener());
        }
    }
}
