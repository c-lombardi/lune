//! Properties: everything the library knows about one track, read from the
//! DB on a thread of its own, as rows grouped into sections.

#![expect(
    unsafe_code,
    reason = "the CXX-Qt bridge below generates its FFI glue as unsafe code"
)]

use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::mpsc::{self, Sender};

use cxx_qt::{CxxQtThread, CxxQtType, Threading};
use cxx_qt_lib::{QHash, QHashPair_i32_QByteArray, QModelIndex, QString, QVariant};
use lune_core::{TagEntry, TrackProperties, file_type};

use crate::connections::{self, Access};
use crate::file_manager::{self, FileManager};
use crate::format;
use crate::list_model::{self, Role, text};
use crate::property::set;
use crate::session;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!(<QtCore/QAbstractListModel>);
        type QAbstractListModel = crate::list_model::QAbstractListModel;

        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("lune-app/src/clipboard.h");
        #[namespace = "lune"]
        #[cxx_name = "setClipboardText"]
        fn set_clipboard_text(text: &QString);
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element = "TrackProperties"]
        #[qml_singleton]
        #[base = QAbstractListModel]
        /// The file name of the track shown.
        #[qproperty(QString, title, READ, NOTIFY)]
        #[qproperty(bool, loading, READ, NOTIFY)]
        /// The rows are the track's: Copy as JSON has something to copy.
        #[qproperty(bool, found, READ, NOTIFY)]
        /// Show in Folder has a file to show: the track is still there.
        #[qproperty(bool, revealable, READ, NOTIFY)]
        /// Why there are no rows, or empty.
        #[qproperty(QString, message, READ, NOTIFY)]
        type PropertiesModel = super::PropertiesModelRust;
    }

    unsafe extern "RustQt" {
        /// Loads track `track_id`, and asks for the dialog with `shown`.
        #[qinvokable]
        fn show(self: Pin<&mut PropertiesModel>, track_id: i64);

        /// What Ctrl+I shows: the first track selected in the pane
        /// selected in last, by each pane's `TrackSelection.selectedAt`
        /// (0 for a hidden pane). A track id of -1 is a track no longer in
        /// the library.
        #[qinvokable]
        #[cxx_name = "showSelected"]
        fn show_selected(
            self: Pin<&mut PropertiesModel>,
            view_track_id: i64,
            view_selected_at: i64,
            queue_track_id: i64,
            queue_selected_at: i64,
        );

        #[qinvokable]
        #[cxx_name = "copyJson"]
        fn copy_json(self: &PropertiesModel);

        #[qinvokable]
        #[cxx_name = "showInFolder"]
        fn show_in_folder(self: &PropertiesModel);

        #[qsignal]
        fn shown(self: Pin<&mut PropertiesModel>);

        #[qinvokable]
        #[cxx_override]
        fn data(self: &PropertiesModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &PropertiesModel, parent: &QModelIndex) -> i32;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &PropertiesModel) -> QHash_i32_QByteArray;

        #[inherit]
        #[cxx_name = "beginResetModel"]
        fn begin_reset_model(self: Pin<&mut PropertiesModel>);

        #[inherit]
        #[cxx_name = "endResetModel"]
        fn end_reset_model(self: Pin<&mut PropertiesModel>);
    }

    impl cxx_qt::Threading for PropertiesModel {}
}

#[derive(Debug, PartialEq)]
pub struct Row {
    section: String,
    name: String,
    value: String,
    /// For a time, shown in the user's locale instead of `value`.
    date_ms: Option<f64>,
}

const ROLES: &[Role<Row>] = &[
    ("section", |r| text(&r.section)),
    ("name", |r| text(&r.name)),
    ("value", |r| text(&r.value)),
    ("date", |r| {
        r.date_ms
            .map_or_else(QVariant::default, |ms| QVariant::from(&ms))
    }),
];

#[derive(Default)]
pub struct PropertiesModelRust {
    title: QString,
    loading: bool,
    found: bool,
    revealable: bool,
    message: QString,
    rows: Vec<Row>,
    json: String,
    file: Option<PathBuf>,
    /// Counts `show` calls, so a slow read for an earlier one is dropped.
    generation: u64,
    /// Asks for track ids to be read, by generation; started by the first `show`.
    reads: Option<Sender<(u64, i64)>>,
}

const GONE: &str = "This track is no longer in the library";
/// The error itself is reported in the error banner.
const UNREADABLE: &str = "The track's properties couldn't be read";

/// What the dialog shows for one read of a track.
#[derive(Debug, Default, PartialEq)]
struct Shown {
    title: String,
    message: String,
    rows: Vec<Row>,
    json: String,
    /// What Show in Folder reveals; `None` while the track is unavailable.
    file: Option<PathBuf>,
}

impl Shown {
    fn of(read: &lune_core::Result<Option<TrackProperties>>) -> Self {
        let properties = match read {
            Ok(Some(properties)) => properties,
            Ok(None) => return Self::message(GONE),
            Err(_) => return Self::message(UNREADABLE),
        };
        let json = properties.to_json().unwrap_or_else(|err| {
            tracing::warn!(%err, "could not write the track's properties as JSON");
            String::new()
        });
        Self {
            title: Path::new(&properties.path)
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default(),
            message: String::new(),
            rows: rows(properties),
            json,
            file: properties
                .missing_ns
                .is_none()
                .then(|| PathBuf::from(&properties.path)),
        }
    }

    fn message(message: &str) -> Self {
        Self {
            message: message.to_owned(),
            ..Self::default()
        }
    }
}

impl qobject::PropertiesModel {
    fn show(mut self: Pin<&mut Self>, track_id: i64) {
        let generation = self.as_mut().open(Shown::default(), true);
        let reads = match self.as_mut().rust_mut().reads.take() {
            Some(reads) => reads,
            None => match start_reads(self.qt_thread()) {
                Ok(reads) => reads,
                Err(err) => {
                    session::report_error(&format!("Properties are unavailable: {err}"));
                    self.fail(generation);
                    return;
                }
            },
        };
        if reads.send((generation, track_id)).is_ok() {
            self.as_mut().rust_mut().reads = Some(reads);
        } else {
            // The thread is gone; the next `show` starts another.
            self.fail(generation);
        }
    }

    fn show_selected(
        mut self: Pin<&mut Self>,
        view_track_id: i64,
        view_selected_at: i64,
        queue_track_id: i64,
        queue_selected_at: i64,
    ) {
        match selected_track(
            (view_track_id, view_selected_at),
            (queue_track_id, queue_selected_at),
        ) {
            Some(track_id) if track_id >= 0 => self.show(track_id),
            Some(_) => {
                self.as_mut().open(Shown::message(GONE), false);
            }
            None => {}
        }
    }

    /// Shows `shown` in the dialog, asking for it, and returns the new
    /// generation.
    fn open(mut self: Pin<&mut Self>, shown: Shown, loading: bool) -> u64 {
        let generation = self.generation + 1;
        self.as_mut().rust_mut().generation = generation;
        self.as_mut().display(shown);
        set!(self, loading, loading_changed, loading);
        self.as_mut().shown();
        generation
    }

    fn apply(
        mut self: Pin<&mut Self>,
        generation: u64,
        read: lune_core::Result<Option<TrackProperties>>,
    ) {
        if generation != self.generation {
            return;
        }
        if let Err(err) = &read {
            session::report_error(&format!("The track's properties could not be read: {err}"));
        }
        self.as_mut().display(Shown::of(&read));
        set!(self, loading, loading_changed, false);
    }

    fn fail(mut self: Pin<&mut Self>, generation: u64) {
        if generation != self.generation {
            return;
        }
        self.as_mut().display(Shown::message(UNREADABLE));
        set!(self, loading, loading_changed, false);
    }

    fn display(mut self: Pin<&mut Self>, shown: Shown) {
        let found = !shown.rows.is_empty();
        let revealable = shown.file.is_some();
        self.as_mut().begin_reset_model();
        self.as_mut().rust_mut().rows = shown.rows;
        self.as_mut().rust_mut().json = shown.json;
        self.as_mut().rust_mut().file = shown.file;
        self.as_mut().end_reset_model();
        set!(self, title, title_changed, QString::from(&shown.title));
        set!(
            self,
            message,
            message_changed,
            QString::from(&shown.message)
        );
        set!(self, found, found_changed, found);
        set!(self, revealable, revealable_changed, revealable);
    }

    fn copy_json(&self) {
        if !self.json.is_empty() {
            qobject::set_clipboard_text(&QString::from(&self.json));
        }
    }

    fn show_in_folder(&self) {
        let Some(file) = self.file.clone() else {
            return;
        };
        let report = |err: std::io::Error| {
            session::report_error(&format!("The file could not be shown in its folder: {err}"));
        };
        let spawned = std::thread::Builder::new()
            .name("lune-reveal".into())
            .spawn(move || file_manager::system().reveal(&file).unwrap_or_else(report));
        if let Err(err) = spawned {
            report(err);
        }
    }

    fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        list_model::data(ROLES, list_model::item(&self.rows, index.row()), role)
    }

    fn row_count(&self, parent: &QModelIndex) -> i32 {
        list_model::row_count(self.rows.len(), parent)
    }

    fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        list_model::role_names(ROLES)
    }
}

/// Reads properties on a thread with its own read-only connection.
fn start_reads(
    qt_thread: CxxQtThread<qobject::PropertiesModel>,
) -> std::io::Result<Sender<(u64, i64)>> {
    let (tx, rx) = mpsc::channel::<(u64, i64)>();
    std::thread::Builder::new()
        .name("lune-properties".into())
        .spawn(move || {
            let library = connections::open(Access::ReadOnly, "Properties are unavailable");
            while let Ok(first) = rx.recv() {
                // Only the latest matters: `apply` drops the others.
                let Some((generation, track_id)) =
                    std::iter::once(first).chain(rx.try_iter()).last()
                else {
                    continue;
                };
                // A read leaves nothing half-done in the connection, so it is
                // still fine to use after a panic.
                let read = library.as_ref().map(|library| {
                    std::panic::catch_unwind(AssertUnwindSafe(|| {
                        library.track_properties(track_id)
                    }))
                });
                let queued = qt_thread.queue(move |model| match read {
                    Some(Ok(read)) => model.apply(generation, read),
                    Some(Err(_)) => {
                        session::report_error("Reading the track's properties failed unexpectedly");
                        model.fail(generation);
                    }
                    // Why is already shown.
                    None => model.fail(generation),
                });
                if queued.is_err() {
                    break;
                }
            }
        })?;
    Ok(tx)
}

/// The track of the pane `Ctrl+I` uses: of each pane's (first selected
/// track, when it was selected), the one selected last. `None` when neither
/// has a selection. The id is negative for a track no longer in the library.
fn selected_track(view: (i64, i64), queue: (i64, i64)) -> Option<i64> {
    [view, queue]
        .into_iter()
        .filter(|&(_, selected_at)| selected_at > 0)
        .max_by_key(|&(_, selected_at)| selected_at)
        .map(|(track_id, _)| track_id)
}

#[derive(Default)]
struct Rows(Vec<Row>);

impl Rows {
    fn add(&mut self, section: &str, name: &str, value: String) {
        self.push(section, name, value, None);
    }

    /// "Never" when there's no time.
    fn date(&mut self, name: &str, ns: Option<i64>) {
        let value = if ns.is_some() { "" } else { "Never" };
        self.push("File", name, value.to_owned(), ns.map(format::epoch_ms));
    }

    fn push(&mut self, section: &str, name: &str, value: String, date_ms: Option<f64>) {
        self.0.push(Row {
            section: section.to_owned(),
            name: name.to_owned(),
            value,
            date_ms,
        });
    }
}

fn rows(p: &TrackProperties) -> Vec<Row> {
    let mut rows = Rows::default();
    rows.add("File", "Location", p.path.clone());
    rows.add("File", "Size", format::file_size(p.size));
    rows.date("Modified", p.modified_ns);
    rows.date("Added", p.added_ns);
    rows.date("Last Played", p.played_ns);
    if p.missing_ns.is_some() {
        rows.date("Unavailable Since", p.missing_ns);
    }

    let audio = p.details.as_ref().map(|d| &d.properties);
    rows.add("Audio", "Format", file_type(&p.codec));
    rows.add("Audio", "Duration", format::long_duration(p.duration_ms));
    if let Some(hz) = audio.and_then(|a| a.sample_rate).or(p.sample_rate) {
        rows.add("Audio", "Sample Rate", format::sample_rate(hz));
    }
    if let Some(bits) = audio.and_then(|a| a.bit_depth) {
        rows.add("Audio", "Bit Depth", format!("{bits}-bit"));
    }
    if let Some(count) = audio.and_then(|a| a.channels) {
        rows.add("Audio", "Channels", format::channels(count));
    }
    if p.bitrate_kbps.is_some() {
        rows.add("Audio", "Bit Rate", format::bit_rate(p.bitrate_kbps));
    }
    if let Some(kbps) = audio.and_then(|a| a.overall_bitrate_kbps) {
        rows.add("Audio", "Overall Bit Rate", format::bit_rate(Some(kbps)));
    }

    match &p.details {
        None => rows.add("Tags", "", "Read at the next library scan".to_owned()),
        Some(details) if details.tags.is_empty() => rows.add("Tags", "", "None".to_owned()),
        Some(details) => {
            for entry in &details.tags {
                rows.add(&entry.tag, &entry.key, entry_value(entry));
            }
        }
    }
    for picture in p.details.iter().flat_map(|d| &d.pictures) {
        let mut parts: Vec<String> = picture.mime.iter().cloned().collect();
        if let (Some(w), Some(h)) = (picture.width, picture.height) {
            parts.push(format!("{w} × {h}"));
        }
        parts.push(format::file_size(picture.bytes as u64));
        parts.extend(picture.description.iter().cloned());
        rows.add("Pictures", &picture.kind, parts.join(", "));
    }
    rows.0
}

fn entry_value(entry: &TagEntry) -> String {
    match (&entry.value, entry.bytes) {
        (Some(text), _) => text.clone(),
        (None, Some(bytes)) => format!("Binary data, {}", format::file_size(bytes as u64)),
        (None, None) => String::new(),
    }
}

#[cfg(test)]
#[path = "tests/properties_model_test.rs"]
mod tests;
