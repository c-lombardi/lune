use std::sync::{Mutex, PoisonError};

use domain_grouping_bar_contracts::{GroupingListener, Selection};
use domain_session_grouping_bar_contracts::GroupingSession;

/// The source the UI shows, shared by every thread that asks, and told to
/// every listener when it changes.
#[derive(Default)]
pub struct SharedGroupingSession {
    current: Mutex<Option<Selection>>,
    listeners: Mutex<Vec<GroupingListener>>,
}

impl SharedGroupingSession {
    /// The listeners, cloned so none is called under the lock.
    fn listeners(&self) -> Vec<GroupingListener> {
        self.listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }
}

impl GroupingSession for SharedGroupingSession {
    fn current(&self) -> Option<Selection> {
        *self.current.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn set_current(&self, selection: Selection) {
        {
            let mut current = self.current.lock().unwrap_or_else(PoisonError::into_inner);
            if *current == Some(selection) {
                return;
            }
            *current = Some(selection);
        }
        for listener in self.listeners() {
            listener(selection);
        }
    }

    fn subscribe(&self, listener: GroupingListener) {
        let current = self.current();
        self.listeners
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(listener.clone());
        if let Some(selection) = current {
            listener(selection);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;
    use domain_grouping_bar_contracts::{Grouping, TabKind};

    fn albums() -> Selection {
        Selection {
            kind: TabKind::Grouping,
            grouping: Some(Grouping::Album),
        }
    }

    fn artists() -> Selection {
        Selection {
            kind: TabKind::Grouping,
            grouping: Some(Grouping::Artist),
        }
    }

    #[test]
    fn starts_with_nothing_chosen() {
        assert_eq!(SharedGroupingSession::default().current(), None);
    }

    #[test]
    fn remembers_the_last_choice() {
        let session = SharedGroupingSession::default();
        session.set_current(albums());
        assert_eq!(session.current(), Some(albums()));
    }

    #[test]
    fn tells_a_subscriber_each_change() {
        let session = SharedGroupingSession::default();
        let heard = Arc::new(Mutex::new(Vec::new()));
        let recorder = Arc::clone(&heard);
        session.subscribe(Arc::new(move |selection| {
            recorder.lock().unwrap().push(selection);
        }));
        session.set_current(albums());
        session.set_current(artists());
        assert_eq!(*heard.lock().unwrap(), [albums(), artists()]);
    }

    #[test]
    fn a_new_subscriber_hears_the_current_choice_at_once() {
        let session = SharedGroupingSession::default();
        session.set_current(albums());
        let heard = Arc::new(Mutex::new(None));
        let recorder = Arc::clone(&heard);
        session.subscribe(Arc::new(move |selection| {
            *recorder.lock().unwrap() = Some(selection);
        }));
        assert_eq!(*heard.lock().unwrap(), Some(albums()));
    }

    #[test]
    fn choosing_the_same_source_twice_notifies_once() {
        let session = SharedGroupingSession::default();
        let heard = Arc::new(Mutex::new(0));
        let counter = Arc::clone(&heard);
        session.subscribe(Arc::new(move |_| *counter.lock().unwrap() += 1));
        session.set_current(albums());
        session.set_current(albums());
        assert_eq!(*heard.lock().unwrap(), 1);
    }
}
