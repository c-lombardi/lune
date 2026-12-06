use api_window_layout_contracts::{WindowLayoutApi, WindowLayoutView, WindowSizes};
use domain_data_window_layout_contracts::WindowStore;
use domain_session_window_layout_contracts::WindowLayoutSession;
use domain_window_layout_contracts::{LayoutView, WindowLayoutDomain};
use lune_core::WindowState;

/// The window layout API, wired to its domain, session, and store ports.
pub struct WindowLayout {
    domain: Box<dyn WindowLayoutDomain>,
    session: Box<dyn WindowLayoutSession>,
    store: Box<dyn WindowStore>,
}

impl WindowLayout {
    pub fn new(
        domain: Box<dyn WindowLayoutDomain>,
        session: Box<dyn WindowLayoutSession>,
        store: Box<dyn WindowStore>,
    ) -> Self {
        Self {
            domain,
            session,
            store,
        }
    }

    fn run_view(&self, layout: LayoutView) -> WindowLayoutView {
        WindowLayoutView {
            width: i32::try_from(layout.width).unwrap_or(i32::MAX),
            height: i32::try_from(layout.height).unwrap_or(i32::MAX),
            maximized: layout.maximized,
            filter_pane_width: i32::try_from(layout.filter_pane_width).unwrap_or(i32::MAX),
            queue_pane_width: i32::try_from(layout.queue_pane_width).unwrap_or(i32::MAX),
            queue_shown: layout.queue_shown,
            hidden_columns: layout
                .hidden_columns
                .iter()
                .map(|column| column.name().to_owned())
                .collect(),
            album_grid: layout.album_grid,
        }
    }
}

impl WindowLayoutApi for WindowLayout {
    fn view(&self) -> WindowLayoutView {
        let layout = self.domain.view(&self.session.saved());
        self.run_view(layout)
    }

    fn fit(
        &self,
        available_width: u32,
        available_height: u32,
        main_pane_width: f64,
    ) -> WindowLayoutView {
        let layout = self.domain.fitted(
            &self.session.saved(),
            available_width,
            available_height,
            self.domain.pixels(main_pane_width),
        );
        self.run_view(layout)
    }

    fn save(&self, window: WindowSizes) -> Result<(), String> {
        if self.session.bench() {
            return Ok(());
        }
        let (volume, muted) = self.session.volume();
        let state = WindowState {
            width: self.domain.pixels(window.width),
            height: self.domain.pixels(window.height),
            maximized: window.maximized,
            filter_pane_width: self.domain.pixels(window.filter_pane_width),
            queue_pane_width: self.domain.pixels(window.queue_pane_width),
            queue_shown: window.queue_shown,
            hidden_columns: self.session.hidden_columns(),
            album_grid: window.album_grid,
            browse: self.session.browse(),
            volume_percent: self.domain.percent(volume),
            muted,
        };
        self.store.save(&state).map_err(|err| err.to_string())
    }

    fn set_column_shown(&self, column: &str, shown: bool) -> Option<Vec<String>> {
        let hidden =
            self.domain
                .with_column_shown(&self.session.hidden_columns(), column, shown)?;
        let names: Vec<String> = hidden
            .iter()
            .map(|column| column.name().to_owned())
            .collect();
        self.session.set_hidden_columns(hidden);
        Some(names)
    }

    fn column_widths(&self, available: f64, hidden: &[String]) -> Vec<f64> {
        self.domain.column_widths(available, hidden)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::{Arc, Mutex};

    use api_window_layout_contracts::WindowSizes;
    use domain_data_window_layout_contracts::{StoreError, WindowStore};
    use domain_window_layout_contracts::LayoutView;
    use lune_core::{BrowseState, SortColumn, WindowState};

    use super::*;

    struct FixedDomain;

    impl WindowLayoutDomain for FixedDomain {
        fn view(&self, state: &WindowState) -> LayoutView {
            LayoutView {
                width: state.width,
                height: state.height,
                maximized: state.maximized,
                filter_pane_width: state.filter_pane_width,
                queue_pane_width: state.queue_pane_width,
                queue_shown: state.queue_shown,
                hidden_columns: state.hidden_columns.iter().copied().collect(),
                album_grid: state.album_grid,
            }
        }

        fn fitted(
            &self,
            state: &WindowState,
            available_width: u32,
            _available_height: u32,
            main_pane_width: u32,
        ) -> LayoutView {
            self.view(&WindowState {
                width: available_width,
                filter_pane_width: main_pane_width,
                ..state.clone()
            })
        }

        fn column_widths(&self, available: f64, hidden: &[String]) -> Vec<f64> {
            vec![available, hidden.len() as f64]
        }

        fn with_column_shown(
            &self,
            hidden: &BTreeSet<SortColumn>,
            column: &str,
            shown: bool,
        ) -> Option<BTreeSet<SortColumn>> {
            let column = SortColumn::from_name(column)?;
            let mut hidden = hidden.clone();
            let changed = if shown {
                hidden.remove(&column)
            } else {
                hidden.insert(column)
            };
            changed.then_some(hidden)
        }

        fn pixels(&self, value: f64) -> u32 {
            value.round() as u32
        }

        fn percent(&self, volume: f64) -> u32 {
            ((volume * 100.0).round() as u32).min(100)
        }
    }

    #[derive(Default)]
    struct MemorySession {
        saved: WindowState,
        hidden: Mutex<BTreeSet<SortColumn>>,
        bench: bool,
    }

    impl WindowLayoutSession for MemorySession {
        fn saved(&self) -> WindowState {
            self.saved.clone()
        }

        fn hidden_columns(&self) -> BTreeSet<SortColumn> {
            self.hidden.lock().unwrap().clone()
        }

        fn set_hidden_columns(&self, hidden: BTreeSet<SortColumn>) {
            *self.hidden.lock().unwrap() = hidden;
        }

        fn volume(&self) -> (f64, bool) {
            (0.5, true)
        }

        fn browse(&self) -> BrowseState {
            BrowseState::default()
        }

        fn bench(&self) -> bool {
            self.bench
        }
    }

    #[derive(Clone, Default)]
    struct MemoryStore(Arc<Mutex<Option<WindowState>>>);

    impl MemoryStore {
        fn saved(&self) -> Option<WindowState> {
            self.0.lock().unwrap().clone()
        }
    }

    impl WindowStore for MemoryStore {
        fn save(&self, state: &WindowState) -> Result<(), StoreError> {
            *self.0.lock().unwrap() = Some(state.clone());
            Ok(())
        }
    }

    fn layout(bench: bool) -> WindowLayout {
        WindowLayout::new(
            Box::new(FixedDomain),
            Box::new(MemorySession {
                saved: WindowState {
                    width: 900,
                    ..WindowState::default()
                },
                bench,
                ..MemorySession::default()
            }),
            Box::new(MemoryStore::default()),
        )
    }

    fn sizes() -> WindowSizes {
        WindowSizes {
            width: 1000.4,
            height: 700.5,
            maximized: false,
            filter_pane_width: 200.0,
            queue_pane_width: 300.0,
            queue_shown: true,
            album_grid: true,
        }
    }

    #[test]
    fn view_reports_the_restored_layout() {
        assert_eq!(layout(false).view().width, 900);
    }

    #[test]
    fn fit_asks_the_session_for_the_saved_state_and_the_domain_for_the_fit() {
        let fitted = layout(false).fit(1920, 1080, 800.4);
        assert_eq!(fitted.width, 1920);
        assert_eq!(fitted.filter_pane_width, 800);
    }

    #[test]
    fn save_writes_the_sizes_as_pixels_with_the_session_values() {
        let store = MemoryStore::default();
        let layout = WindowLayout::new(
            Box::new(FixedDomain),
            Box::new(MemorySession::default()),
            Box::new(store.clone()),
        );
        layout.save(sizes()).unwrap();
        let saved = store.saved().unwrap();
        assert_eq!(saved.width, 1000);
        assert_eq!(saved.height, 701);
        assert_eq!(saved.queue_pane_width, 300);
        assert_eq!(saved.volume_percent, 50);
        assert!(saved.muted);
        assert!(saved.album_grid);
    }

    #[test]
    fn a_benchmark_run_saves_nothing() {
        let store = MemoryStore::default();
        let layout = WindowLayout::new(
            Box::new(FixedDomain),
            Box::new(MemorySession {
                bench: true,
                ..MemorySession::default()
            }),
            Box::new(store.clone()),
        );
        layout.save(sizes()).unwrap();
        assert!(store.saved().is_none());
    }

    #[test]
    fn hiding_a_column_reports_the_new_names_and_remembers_them() {
        let layout = layout(false);
        let names = layout.set_column_shown("artist", false).unwrap();
        assert_eq!(names, ["artist"]);
        assert_eq!(layout.column_widths(100.0, &names), [100.0, 1.0]);
    }

    #[test]
    fn a_column_it_does_not_know_changes_nothing() {
        assert!(layout(false).set_column_shown("nope", false).is_none());
    }
}
