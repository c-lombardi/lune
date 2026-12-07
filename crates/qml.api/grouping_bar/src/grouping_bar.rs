use api_grouping_bar_contracts::{
    ApiError, Chosen, GroupingBarApi, GroupingBarTab, GroupingBarView,
};
use domain_data_grouping_bar_contracts::GroupingStore;
use domain_grouping_bar_contracts::{GroupingDomain, GroupingListener, Selection, Tab};
use domain_session_grouping_bar_contracts::GroupingSession;

/// The GroupingBar API, wired to its domain, session, and store ports.
pub struct GroupingBar {
    domain: Box<dyn GroupingDomain>,
    session: Box<dyn GroupingSession>,
    store: Box<dyn GroupingStore>,
    /// The domain's tabs, asked for once: they never change.
    tabs: Vec<Tab>,
}

impl GroupingBar {
    /// Wires the ports and restores the stored source, if there is one.
    ///
    /// A store that cannot be read is reported here, once, rather than on
    /// the first choice; a `save` failure later still comes back as
    /// [`ApiError::NotSaved`].
    pub fn new(
        domain: Box<dyn GroupingDomain>,
        session: Box<dyn GroupingSession>,
        store: Box<dyn GroupingStore>,
    ) -> Result<Self, ApiError> {
        let bar = Self::unrestored(domain, session, store);
        bar.restore()?;
        Ok(bar)
    }

    /// Wires the ports without reading the store, for when a broken store
    /// should not keep the bar from working.
    pub fn unrestored(
        domain: Box<dyn GroupingDomain>,
        session: Box<dyn GroupingSession>,
        store: Box<dyn GroupingStore>,
    ) -> Self {
        let tabs = domain.tabs();
        Self {
            domain,
            session,
            store,
            tabs,
        }
    }

    /// Makes the stored source the current one, if there is one.
    pub fn restore(&self) -> Result<(), ApiError> {
        let restored = self
            .store
            .load()
            .map_err(|err| ApiError::NotSaved(err.to_string()))?;
        if let Some(selection) = restored {
            self.session.set_current(selection);
        }
        Ok(())
    }

    fn view_with(&self, current: Option<Selection>) -> GroupingBarView {
        let current_id = current.map(|selection| selection.id());
        let tabs = self
            .tabs
            .iter()
            .map(|tab| GroupingBarTab {
                kind: tab.kind,
                id: tab.id().to_owned(),
                title: tab.title.to_owned(),
                current: current_id == Some(tab.id()),
            })
            .collect();
        GroupingBarView { tabs }
    }
}

impl GroupingBarApi for GroupingBar {
    fn view(&self) -> GroupingBarView {
        self.view_with(self.session.current())
    }

    fn choose(&self, id: &str) -> Result<Chosen, ApiError> {
        let selection = self.domain.resolve(id)?;
        self.session.set_current(selection);
        self.store
            .save(&selection)
            .map_err(|err| ApiError::NotSaved(err.to_string()))?;
        Ok(Chosen {
            selection,
            view: self.view_with(Some(selection)),
        })
    }

    fn subscribe(&self, listener: GroupingListener) {
        self.session.subscribe(listener);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    use super::*;
    use domain_grouping_bar_contracts::{ChooseError, Grouping, Tab, TabKind};

    fn albums() -> Selection {
        Selection {
            kind: TabKind::Grouping,
            grouping: Some(Grouping::Album),
        }
    }

    struct OneTab;

    impl GroupingDomain for OneTab {
        fn tabs(&self) -> Vec<Tab> {
            vec![Tab {
                kind: TabKind::Grouping,
                grouping: Some(Grouping::Album),
                title: "Albums",
            }]
        }

        fn resolve(&self, id: &str) -> Result<Selection, ChooseError> {
            if id == Grouping::Album.name() {
                Ok(albums())
            } else {
                Err(ChooseError::UnknownTab)
            }
        }
    }

    /// Counts how often the domain is asked for its tabs.
    struct CountingDomain {
        calls: Arc<AtomicUsize>,
    }

    impl GroupingDomain for CountingDomain {
        fn tabs(&self) -> Vec<Tab> {
            self.calls.fetch_add(1, Ordering::Relaxed);
            OneTab.tabs()
        }

        fn resolve(&self, id: &str) -> Result<Selection, ChooseError> {
            OneTab.resolve(id)
        }
    }

    #[derive(Default)]
    struct MemorySession(Mutex<Option<Selection>>, Mutex<Vec<GroupingListener>>);

    impl GroupingSession for MemorySession {
        fn current(&self) -> Option<Selection> {
            *self.0.lock().unwrap()
        }

        fn set_current(&self, selection: Selection) {
            *self.0.lock().unwrap() = Some(selection);
            for listener in self.1.lock().unwrap().clone() {
                listener(selection);
            }
        }

        fn subscribe(&self, listener: GroupingListener) {
            if let Some(current) = self.current() {
                listener(current);
            }
            self.1.lock().unwrap().push(listener);
        }
    }

    #[derive(Default)]
    struct MemoryStore {
        saved: Mutex<Option<Selection>>,
        fails: Arc<AtomicBool>,
    }

    impl GroupingStore for MemoryStore {
        fn load(
            &self,
        ) -> Result<Option<Selection>, domain_data_grouping_bar_contracts::StoreError> {
            if self.fails.load(Ordering::Relaxed) {
                return Err(domain_data_grouping_bar_contracts::StoreError::Io(
                    "unavailable".into(),
                ));
            }
            Ok(*self.saved.lock().unwrap())
        }

        fn save(
            &self,
            selection: &Selection,
        ) -> Result<(), domain_data_grouping_bar_contracts::StoreError> {
            if self.fails.load(Ordering::Relaxed) {
                return Err(domain_data_grouping_bar_contracts::StoreError::Io(
                    "unavailable".into(),
                ));
            }
            *self.saved.lock().unwrap() = Some(*selection);
            Ok(())
        }
    }

    fn bar(store: MemoryStore) -> GroupingBar {
        GroupingBar::new(
            Box::new(OneTab),
            Box::new(MemorySession::default()),
            Box::new(store),
        )
        .unwrap()
    }

    #[test]
    fn nothing_is_current_before_a_choice() {
        let view = bar(MemoryStore::default()).view();
        assert!(view.tabs.iter().all(|tab| !tab.current));
    }

    #[test]
    fn choosing_returns_the_selection_and_marks_the_tab() {
        let bar = bar(MemoryStore::default());
        let chosen = bar.choose("album").unwrap();
        assert_eq!(chosen.selection, albums());
        assert!(chosen.view.tabs[0].current);
        assert_eq!(bar.view(), chosen.view);
    }

    #[test]
    fn an_unknown_tab_is_rejected_and_changes_nothing() {
        let bar = bar(MemoryStore::default());
        assert_eq!(bar.choose("nope"), Err(ApiError::UnknownTab));
        assert!(bar.view().tabs.iter().all(|tab| !tab.current));
    }

    #[test]
    fn a_save_failure_still_applies_and_tells_listeners() {
        let fails = Arc::new(AtomicBool::new(false));
        let store = MemoryStore {
            saved: Mutex::new(None),
            fails: Arc::clone(&fails),
        };
        let bar = GroupingBar::new(
            Box::new(OneTab),
            Box::new(MemorySession::default()),
            Box::new(store),
        )
        .unwrap();
        let heard = Arc::new(Mutex::new(None));
        let recorder = Arc::clone(&heard);
        bar.subscribe(Arc::new(move |selection| {
            *recorder.lock().unwrap() = Some(selection);
        }));
        // Fail only after construction, so the restore is unaffected.
        fails.store(true, Ordering::Relaxed);
        assert!(matches!(bar.choose("album"), Err(ApiError::NotSaved(_))));
        assert_eq!(*heard.lock().unwrap(), Some(albums()));
    }

    #[test]
    fn new_restores_the_stored_source() {
        let store = MemoryStore::default();
        store.save(&albums()).unwrap();
        let bar = bar(store);
        assert!(bar.view().tabs[0].current);
    }

    #[test]
    fn a_store_that_cannot_be_read_fails_startup() {
        let store = MemoryStore {
            saved: Mutex::new(None),
            fails: Arc::new(AtomicBool::new(true)),
        };
        assert!(matches!(
            GroupingBar::new(
                Box::new(OneTab),
                Box::new(MemorySession::default()),
                Box::new(store),
            ),
            Err(ApiError::NotSaved(_))
        ));
    }

    #[test]
    fn asks_the_domain_for_its_tabs_once() {
        let calls = Arc::new(AtomicUsize::new(0));
        let bar = GroupingBar::new(
            Box::new(CountingDomain {
                calls: Arc::clone(&calls),
            }),
            Box::new(MemorySession::default()),
            Box::new(MemoryStore::default()),
        )
        .unwrap();
        bar.view();
        bar.choose("album").unwrap();
        bar.view();
        assert_eq!(calls.load(Ordering::Relaxed), 1);
    }
}
