//! The `TrackSelection` bridge: QML's rows, clicks, and drop line, over the
//! [`api_track_selection`] API.
//!
//! Which rows an edit selects is not here: it is in
//! `crates/app/qml.api.domain/track_selection`. This module builds one
//! selection per object the QML side asks, applies the state the API returns,
//! and converts rows and drop lines for QML.

use std::pin::Pin;
use std::sync::OnceLock;

use api_track_selection::TrackSelection;
use api_track_selection_contracts::DropLine;
use api_track_selection_contracts::{SelectionState, TrackSelectionApi};
use cxx_qt::CxxQtType;
use cxx_qt_lib::{QList, QString};
use domain_track_selection::StandardTrackSelectionDomain;

use crate::transport::property::set;
use crate::transport::contract::track_selection::qobject;

static SELECTION: OnceLock<TrackSelection> = OnceLock::new();

/// The selection's API, built once: every track list shares the one
/// selection, as they always have.
fn selection() -> &'static TrackSelection {
    SELECTION.get_or_init(|| TrackSelection::new(Box::new(StandardTrackSelectionDomain)))
}

#[derive(Default)]
pub struct TrackSelectionRust {
    pub(crate) count: i32,
    pub(crate) revision: i32,
    pub(crate) selected_at: i64,
}

fn index(i: i32) -> Option<usize> {
    usize::try_from(i).ok()
}

fn qml_rows(rows: &[usize]) -> QList<i32> {
    let mut list = QList::<i32>::default();
    for row in rows {
        list.append(i32::try_from(*row).unwrap_or(i32::MAX));
    }
    list
}

impl qobject::TrackSelection {
    /// Sets the properties QML reads, notifying only the ones that changed.
    fn apply(mut self: Pin<&mut Self>, state: SelectionState) {
        set!(self, count, count_changed, state.count);
        set!(self, revision, revision_changed, state.revision);
        set!(self, selected_at, selected_at_changed, state.selected_at);
    }

    pub(crate) fn click(self: Pin<&mut Self>, row: i32, extend: bool, toggle: bool) {
        if let Some(row) = index(row) {
            self.apply(selection().click(row, extend, toggle));
        }
    }

    pub(crate) fn keep(self: Pin<&mut Self>, row: i32) {
        if let Some(row) = index(row) {
            self.apply(selection().keep(row));
        }
    }

    pub(crate) fn select_range(self: Pin<&mut Self>, start: i32, count: i32) {
        if let (Some(start), Some(count)) = (index(start), index(count)) {
            self.apply(selection().select_range(start, count));
        }
    }

    pub(crate) fn clear(self: Pin<&mut Self>) {
        self.apply(selection().clear());
    }

    pub(crate) fn contains(&self, row: i32) -> bool {
        index(row).is_some_and(|row| selection().contains(row))
    }

    pub(crate) fn rows(&self) -> QList<i32> {
        qml_rows(&selection().rows())
    }

    pub(crate) fn dragged(&self, row: i32) -> QList<i32> {
        index(row).map_or_else(QList::default, |row| qml_rows(&selection().dragged(row)))
    }

    pub(crate) fn drop_line(&self, row: i32, last_row: i32, drop_row: i32) -> QString {
        let line = index(row).map_or(DropLine::None, |row| {
            selection().drop_line(row, index(last_row), index(drop_row))
        });
        QString::from(match line {
            DropLine::None => "",
            DropLine::Above => "above",
            DropLine::Below => "below",
        })
    }
}
