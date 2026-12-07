//! The `WindowLayout` bridge: QML's properties and invokables over the
//! [`api_window_layout`] API.
//!
//! Fitting, sizing, and converting are the domain's rules
//! (`crates/app/qml.api.domain/window_layout`). The state the layout is saved
//! with, and the file it is written to, arrive as ports this module wires and
//! implements — so all that is left here is reading QML's arguments and
//! setting the properties QML reads.

use std::collections::BTreeSet;
use std::pin::Pin;
use std::sync::OnceLock;

use api_window_layout::WindowLayout;
use api_window_layout_contracts::{WindowLayoutApi, WindowLayoutView, WindowSizes};
use app_core::{BrowseState, SortColumn, WindowState};
use cxx_qt::CxxQtType;
use cxx_qt_lib::{QList, QString, QStringList};
use domain_columns::StandardColumnsDomain;
use domain_data_window_layout::FileWindowStore;
use domain_session_window_layout_contracts::WindowLayoutSession;
use domain_window_layout::StandardWindowLayoutDomain;

use crate::session;
use crate::transport::property::set;
use crate::transport::contract::window_layout::qobject;

static LAYOUT: OnceLock<WindowLayout> = OnceLock::new();

/// The layout's API, built once: it holds no state of its own.
fn layout() -> &'static WindowLayout {
    LAYOUT.get_or_init(|| {
        WindowLayout::new(
            Box::new(StandardWindowLayoutDomain::new(Box::new(
                StandardColumnsDomain,
            ))),
            Box::new(SessionWindowLayout),
            Box::new(FileWindowStore::new(&crate::config().window_state_path)),
        )
    })
}

pub struct WindowLayoutRust {
    pub(crate) width: i32,
    pub(crate) height: i32,
    pub(crate) maximized: bool,
    pub(crate) filter_pane_width: i32,
    pub(crate) queue_pane_width: i32,
    pub(crate) queue_shown: bool,
    pub(crate) hidden_columns: QStringList,
    pub(crate) album_grid: bool,
}

impl From<&WindowLayoutView> for WindowLayoutRust {
    fn from(view: &WindowLayoutView) -> Self {
        Self {
            width: view.width,
            height: view.height,
            maximized: view.maximized,
            filter_pane_width: view.filter_pane_width,
            queue_pane_width: view.queue_pane_width,
            queue_shown: view.queue_shown,
            hidden_columns: view
                .hidden_columns
                .iter()
                .map(|column| QString::from(column.as_str()))
                .collect(),
            album_grid: view.album_grid,
        }
    }
}

impl Default for WindowLayoutRust {
    fn default() -> Self {
        Self::from(&layout().view())
    }
}

impl qobject::WindowLayout {
    /// Sets the sizes QML may change, notifying only the ones that moved.
    fn apply(mut self: Pin<&mut Self>, view: WindowLayoutView) {
        set!(self, width, width_changed, view.width);
        set!(self, height, height_changed, view.height);
        set!(
            self,
            filter_pane_width,
            filter_pane_width_changed,
            view.filter_pane_width
        );
        set!(
            self,
            queue_pane_width,
            queue_pane_width_changed,
            view.queue_pane_width
        );
    }

    pub(crate) fn fit(
        self: Pin<&mut Self>,
        available_width: i32,
        available_height: i32,
        main_pane_width: f64,
    ) {
        let view = layout().fit(
            u32::try_from(available_width).unwrap_or(0),
            u32::try_from(available_height).unwrap_or(0),
            main_pane_width,
        );
        self.apply(view);
    }

    pub(crate) fn save(
        self: Pin<&mut Self>,
        width: f64,
        height: f64,
        maximized: bool,
        filter_pane_width: f64,
        queue_pane_width: f64,
        queue_shown: bool,
    ) {
        let window = WindowSizes {
            width,
            height,
            maximized,
            filter_pane_width,
            queue_pane_width,
            queue_shown,
            album_grid: self.album_grid,
        };
        if let Err(err) = layout().save(window) {
            tracing::warn!(err, "the window layout was not saved");
        }
    }

    pub(crate) fn set_column_shown(mut self: Pin<&mut Self>, column: &QString, shown: bool) {
        let column = column.to_string();
        if let Some(hidden) = layout().set_column_shown(&column, shown) {
            let names: QStringList = hidden
                .iter()
                .map(|name| QString::from(name.as_str()))
                .collect();
            set!(self, hidden_columns, hidden_columns_changed, names);
        }
    }

    pub(crate) fn column_widths(&self, available: f64, hidden: &QStringList) -> QList<f64> {
        let hidden: Vec<String> = hidden.iter().map(ToString::to_string).collect();
        layout()
            .column_widths(available, &hidden)
            .into_iter()
            .collect()
    }
}

/// The session state, as the layout reads and writes it.
struct SessionWindowLayout;

impl WindowLayoutSession for SessionWindowLayout {
    fn saved(&self) -> WindowState {
        session::saved_window().clone()
    }

    fn hidden_columns(&self) -> BTreeSet<SortColumn> {
        session::hidden_columns()
    }

    fn set_hidden_columns(&self, hidden: BTreeSet<SortColumn>) {
        session::set_hidden_columns(hidden);
    }

    fn volume(&self) -> (f64, bool) {
        session::volume()
    }

    fn browse(&self) -> BrowseState {
        session::browse()
    }

    fn bench(&self) -> bool {
        crate::config().bench
    }
}
