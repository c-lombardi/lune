//! The queue panel. It shows the rows the Queue API resolves, taken on
//! `refresh()` after every change; the playing row comes from the session
//! through the same view. Queued tracks whose files are missing are
//! flagged, as playback skips them.

use std::pin::Pin;
use std::sync::Arc;

use api_queue_contracts::QueueRow;
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QHash, QHashPair_i32_QByteArray, QModelIndex, QString, QVariant};

use crate::api::domain::data::covers::{self, CoverRows};
use crate::api::queue;
use crate::models::list_model::{self, Role, text};
use crate::qml::property::set;
use crate::qml::queue::qobject;
use library_player_preferences_queue_track_properties_format as format;

const ROLES: &[Role<QueueRow>] = &[
    ("title", |row| text(&row.title)),
    ("artist", |row| {
        row.artist
            .as_deref()
            .map_or_else(QVariant::default, |artist| text(&format::artist(artist)))
    }),
    ("duration", |row| {
        row.duration_ms
            .map_or_else(QVariant::default, |ms| text(&format::duration(ms)))
    }),
    ("cover", |row| covers::url(row.art_id)),
    ("missing", |row| QVariant::from(&row.missing)),
];

const COVER_ROLE: i32 = list_model::role_id(ROLES, "cover");

pub struct QueueRust {
    pub(crate) current_row: i32,
    pub(crate) count: i32,
    pub(crate) total_duration: QString,
    rows: Vec<QueueRow>,
    /// The rows showing each cover, so a finished cover doesn't scan the queue.
    cover_rows: CoverRows,
}

impl Default for QueueRust {
    fn default() -> Self {
        let view = queue::view();
        let cover_rows = cover_rows(&view.rows);
        Self {
            current_row: row_index(view.current),
            count: i32::try_from(view.rows.len()).unwrap_or(i32::MAX),
            total_duration: QString::from(&format::long_duration(view.total_ms)),
            rows: view.rows,
            cover_rows,
        }
    }
}

impl cxx_qt::Initialize for qobject::Queue {
    fn initialize(self: Pin<&mut Self>) {
        covers::update_rows_on_ready(self.qt_thread(), |model| &model.cover_rows, COVER_ROLE);
        // The API pings on every queue, library, or current-row change.
        let thread = self.qt_thread();
        queue::subscribe(Arc::new(move || {
            let _ = thread.queue(|mut model| model.refresh());
        }));
    }
}

impl qobject::Queue {
    fn refresh(mut self: Pin<&mut Self>) {
        let view = queue::view();
        let current_row = row_index(view.current);
        if view.rows == self.rows {
            // Only the row the player is on moved: no reset, so the queue
            // keeps its selection and scroll position.
            set!(self, current_row, current_row_changed, current_row);
            return;
        }
        let cover_rows = cover_rows(&view.rows);
        let count = i32::try_from(view.rows.len()).unwrap_or(i32::MAX);
        let total_duration = QString::from(&format::long_duration(view.total_ms));
        self.as_mut().begin_reset_model();
        {
            let mut rust = self.as_mut().rust_mut();
            rust.rows = view.rows;
            rust.cover_rows = cover_rows;
        }
        self.as_mut().end_reset_model();
        set!(self, count, count_changed, count);
        set!(self, total_duration, total_duration_changed, total_duration);
        set!(self, current_row, current_row_changed, current_row);
        self.refreshed();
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

/// The API's row number as QML's: `-1` when there is none.
fn row_index(current: Option<usize>) -> i32 {
    current
        .and_then(|row| i32::try_from(row).ok())
        .unwrap_or(-1)
}

fn cover_rows(rows: &[QueueRow]) -> CoverRows {
    covers::rows_by_cover(rows.iter().map(|row| row.art_id))
}

#[cfg(test)]
#[path = "../tests/models/queue_test.rs"]
mod tests;
