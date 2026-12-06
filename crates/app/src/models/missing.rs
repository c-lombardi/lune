//! The Unavailable Tracks list: tracks whose files a scan no longer finds.
//! It shows a copy of the list, taken after each change.

use std::pin::Pin;
use std::rc::Rc;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QHash, QHashPair_i32_QByteArray, QModelIndex, QVariant};
use lune_core::MissingTrack;

use crate::api::domain::session::{self, Change};
use crate::models::list_model::{self, Role, text};
use crate::qml::missing::qobject;
use library_player_preferences_queue_track_properties_format as format;

const ROLES: &[Role<MissingTrack>] = &[
    ("label", |t| text(&label(t))),
    ("path", |t| text(&t.path.display().to_string())),
    // A JavaScript time, so QML can show it as a local date.
    ("missingSince", |t| {
        QVariant::from(&format::epoch_ms(t.missing_ns))
    }),
    ("trackId", |t| QVariant::from(&t.id)),
];

#[derive(Default)]
pub struct MissingModelRust {
    tracks: Rc<Vec<MissingTrack>>,
}

impl cxx_qt::Initialize for qobject::MissingModel {
    fn initialize(self: Pin<&mut Self>) {
        session::on_change(self.qt_thread(), Change::Missing, Self::refresh);
    }
}

impl qobject::MissingModel {
    fn refresh(mut self: Pin<&mut Self>) {
        let tracks = session::missing();
        self.as_mut().begin_reset_model();
        self.as_mut().rust_mut().tracks = tracks;
        self.as_mut().end_reset_model();
    }

    pub(crate) fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        list_model::data(ROLES, list_model::item(&self.tracks, index.row()), role)
    }

    pub(crate) fn row_count(&self, parent: &QModelIndex) -> i32 {
        list_model::row_count(self.tracks.len(), parent)
    }

    pub(crate) fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        list_model::role_names(ROLES)
    }
}

/// Built here rather than with QML's `arg()`, which would also fill in
/// placeholders such as `%2` that the tag text itself contains.
fn label(track: &MissingTrack) -> String {
    format!(
        "{} – {} · {}",
        track.title,
        format::artist(track.artist.as_deref().unwrap_or_default()),
        format::album(&track.album)
    )
}

#[cfg(test)]
#[path = "../tests/models/missing_test.rs"]
mod tests;
