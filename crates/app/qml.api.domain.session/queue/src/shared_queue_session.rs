use std::sync::{Mutex, PoisonError};

use domain_session_queue_contracts::{QueueSession, SessionListener};

/// The current row, and the listeners told when it changes.
///
/// Listeners run outside every lock, so one that asks the session or the
/// API for the current view cannot deadlock it.
#[derive(Default)]
pub struct SharedQueueSession {
    current: Mutex<Option<usize>>,
    listeners: Mutex<Vec<SessionListener>>,
}

impl SharedQueueSession {
    fn lock_current(&self) -> std::sync::MutexGuard<'_, Option<usize>> {
        self.current.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn lock_listeners(&self) -> std::sync::MutexGuard<'_, Vec<SessionListener>> {
        self.listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

impl QueueSession for SharedQueueSession {
    fn current(&self) -> Option<usize> {
        *self.lock_current()
    }

    fn set_current(&self, current: Option<usize>) {
        let changed = {
            let mut held = self.lock_current();
            if *held == current {
                false
            } else {
                *held = current;
                true
            }
        };
        if !changed {
            return;
        }
        let listeners = self.lock_listeners().clone();
        for listener in listeners {
            listener(current);
        }
    }

    fn subscribe(&self, listener: SessionListener) {
        self.lock_listeners().push(listener.clone());
        // Replayed outside the lock, like every other notification.
        listener(self.current());
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use super::*;

    fn recorder() -> (SessionListener, Arc<Mutex<Vec<Option<usize>>>>) {
        let heard = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&heard);
        let listener: SessionListener = Arc::new(move |current| {
            sink.lock().unwrap().push(current);
        });
        (listener, heard)
    }

    #[test]
    fn nothing_is_current_before_the_player_reports_one() {
        assert_eq!(SharedQueueSession::default().current(), None);
    }

    #[test]
    fn setting_the_row_tells_every_listener() {
        let session = SharedQueueSession::default();
        let (first, first_heard) = recorder();
        let (second, second_heard) = recorder();
        session.subscribe(first);
        session.subscribe(second);
        session.set_current(Some(3));
        assert_eq!(*first_heard.lock().unwrap(), [None, Some(3)]);
        assert_eq!(*second_heard.lock().unwrap(), [None, Some(3)]);
        assert_eq!(session.current(), Some(3));
    }

    #[test]
    fn the_same_row_twice_is_not_published_twice() {
        let session = SharedQueueSession::default();
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        session.subscribe(Arc::new(move |_| {
            counted.fetch_add(1, Ordering::Relaxed);
        }));
        session.set_current(Some(1));
        session.set_current(Some(1));
        // The subscribe replay, then the one real change.
        assert_eq!(calls.load(Ordering::Relaxed), 2);
    }

    #[test]
    fn a_late_listener_hears_the_current_row_at_once() {
        let session = SharedQueueSession::default();
        session.set_current(Some(4));
        let (listener, heard) = recorder();
        session.subscribe(listener);
        assert_eq!(*heard.lock().unwrap(), [Some(4)]);
    }
}
