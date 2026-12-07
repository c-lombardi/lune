//! The grouping bar's list: the tabs the GroupingBar API offers, with the
//! one the main pane shows marked.
//!
//! The tabs themselves come from the domain (through the API), never from a
//! second copy in the app. The current one is marked from the slice's own
//! session notifications, so choosing a tab needs no answer here, and from
//! the browse state for source changes made elsewhere (an album, a
//! playlist).

use std::pin::Pin;
use std::sync::Arc;

use cxx_qt::casting::Upcast;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QHash, QHashPair_i32_QByteArray, QModelIndex, QString, QVariant};
use domain_grouping_bar_contracts::Selection;

use crate::api::contract::grouping_bar;
use crate::list_model::{self, Role, text};
use crate::session::{self, Change};
use crate::transport::contract::grouping_bar::qobject;

/// One row: a tab of the bar.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Row {
    kind: String,
    id: String,
    title: String,
    current: bool,
}

/// `kind` and `sourceId` are what QML names a tab by.
const ROLES: &[Role<Row>] = &[
    ("title", |row| text(&row.title)),
    ("kind", |row| text(&row.kind)),
    ("sourceId", |row| text(&row.id)),
    ("current", |row| QVariant::from(&row.current)),
];

const CURRENT_ROLE: i32 = list_model::role_id(ROLES, "current");

/// The bar's rows, with the tab the main pane shows marked current.
fn rows() -> Vec<Row> {
    let shown = grouping_bar::id_of(session::browse().source);
    grouping_bar::view()
        .tabs
        .into_iter()
        .map(|tab| {
            let current = tab.id == shown;
            Row {
                kind: tab.kind.name().to_owned(),
                id: tab.id,
                title: tab.title,
                current,
            }
        })
        .collect()
}

pub struct GroupingBarRust {
    rows: Vec<Row>,
}

impl Default for GroupingBarRust {
    fn default() -> Self {
        Self { rows: rows() }
    }
}

impl cxx_qt::Initialize for qobject::GroupingBar {
    fn initialize(self: Pin<&mut Self>) {
        // The session says which tab is chosen, whoever chose it; the
        // subscription also replays the restored source at startup.
        let thread = self.qt_thread();
        grouping_bar::subscribe(Arc::new(move |selection: Selection| {
            let _ = thread.queue(move |mut model| model.chosen(selection));
        }));
        // Changing the source another way (an album, a playlist) doesn't go
        // through the session: follow the browse state for those.
        session::on_change(self.qt_thread(), Change::Browse, Self::browsed);
    }
}

impl qobject::GroupingBar {
    fn browsed(mut self: Pin<&mut Self>) {
        self.as_mut().reload();
    }

    /// The session chose `selection`: mark its tab, and leave the pane to
    /// its own subscription.
    fn chosen(mut self: Pin<&mut Self>, selection: Selection) {
        self.as_mut().mark(selection.id());
    }

    pub(crate) fn choose(self: Pin<&mut Self>, source_id: &QString) {
        let id = source_id.to_string();
        if !self.rows.iter().any(|row| row.id == id) {
            return;
        }
        if let Err(err) = grouping_bar::choose(&id) {
            tracing::warn!(%err, "the grouping bar could not choose {id}");
        }
    }

    fn mark(mut self: Pin<&mut Self>, id: &str) {
        let changed: Vec<i32> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| row.current != (row.id == id))
            .filter_map(|(index, _)| i32::try_from(index).ok())
            .collect();
        if changed.is_empty() {
            return;
        }
        {
            let mut this = self.as_mut().rust_mut();
            for row in &mut this.rows {
                row.current = row.id == id;
            }
        }
        list_model::role_changed(self.upcast_pin(), &changed, CURRENT_ROLE);
    }

    fn reload(mut self: Pin<&mut Self>) {
        let rows = rows();
        if rows == self.rows {
            return;
        }
        self.as_mut().begin_reset_model();
        self.as_mut().rust_mut().rows = rows;
        self.as_mut().end_reset_model();
    }

    pub(crate) fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        list_model::data(ROLES, list_model::item(&self.rows, index.row()), role)
    }

    pub(crate) fn row_count(&self, parent: &QModelIndex) -> i32 {
        list_model::row_count(self.rows.len(), parent)
    }

    pub(crate) fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        list_model::role_names(ROLES)
    }
}
