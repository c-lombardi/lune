//! The playlists by name, for the Playlists pane and the menus that add
//! tracks to one, and the edits made to them there.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::pin::Pin;

use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::{QHash, QHashPair_i32_QByteArray, QList, QModelIndex, QString, QUrl, QVariant};
use lune_core::{Catalog, ListId, MissingTrack, Playlist, Source, m3u};

use crate::models::list_model::{self, Role, text};
use crate::qml::playlists::qobject;
use crate::services::property::set;
use crate::services::session::{self, Change};

/// `label`, `detail`, `count` and `all` are the filter pane's roles.
const ROLES: &[Role<Playlist>] = &[
    ("playlistId", |p| text(&p.id.to_string())),
    ("menuText", |p| text(&menu_text(&p.name))),
    ("label", |p| text(&p.name)),
    ("detail", |_| text("")),
    ("count", |p| {
        QVariant::from(&i32::try_from(p.track_ids.len()).unwrap_or(i32::MAX))
    }),
    ("all", |_| QVariant::from(&false)),
];

#[derive(Default)]
pub struct PlaylistsModelRust {
    pub(crate) count: i32,
    pub(crate) loaded: bool,
    pub(crate) current_row: i32,
    /// By name.
    playlists: Vec<Playlist>,
}

impl cxx_qt::Initialize for qobject::PlaylistsModel {
    fn initialize(mut self: Pin<&mut Self>) {
        self.as_mut().refresh();
        session::on_change(self.qt_thread(), Change::Playlists, Self::refresh);
        session::on_change(self.qt_thread(), Change::Browse, Self::show_current);
    }
}

impl qobject::PlaylistsModel {
    fn refresh(mut self: Pin<&mut Self>) {
        let playlists: Vec<Playlist> = Playlist::by_name(&session::playlists())
            .into_iter()
            .cloned()
            .collect();
        let count = i32::try_from(playlists.len()).unwrap_or(i32::MAX);
        self.as_mut().begin_reset_model();
        self.as_mut().rust_mut().playlists = playlists;
        self.as_mut().end_reset_model();
        set!(self, count, count_changed, count);
        set!(self, loaded, loaded_changed, session::playlists_loaded());
        self.show_current();
    }

    fn show_current(mut self: Pin<&mut Self>) {
        let row = match session::browse().source {
            Source::Playlist { id: Some(id) } => self.playlists.iter().position(|p| p.id == id),
            _ => None,
        };
        let row = row.and_then(|r| i32::try_from(r).ok()).unwrap_or(-1);
        set!(self, current_row, current_row_changed, row);
    }

    pub(crate) fn select(self: Pin<&mut Self>, row: i32) {
        if row == self.current_row {
            return;
        }
        let id = self.id_at(row);
        if !id.is_empty() {
            self.playlist_chosen(id);
        }
    }

    fn playlist(&self, row: i32) -> Option<&Playlist> {
        list_model::item(&self.playlists, row)
    }

    pub(crate) fn id_at(&self, row: i32) -> QString {
        let id = self.playlist(row).map(|p| p.id.to_string());
        QString::from(&id.unwrap_or_default())
    }

    pub(crate) fn name_at(&self, row: i32) -> QString {
        let name = self.playlist(row).map(|p| p.name.as_str());
        QString::from(name.unwrap_or_default())
    }

    pub(crate) fn create(self: Pin<&mut Self>, name: &QString, track_ids: &QList<i64>) -> QString {
        let created = playlist_name(name)
            .and_then(|name| session::create_playlist(name, track_ids.iter().copied().collect()));
        created
            .map(|id| QString::from(&id.to_string()))
            .unwrap_or_default()
    }

    pub(crate) fn rename(self: Pin<&mut Self>, id: &QString, name: &QString) {
        let (Some(id), Some(name)) = (list_id(id), playlist_name(name)) else {
            return;
        };
        session::edit_playlists(|playlists| {
            if let Some(playlist) = playlists.iter_mut().find(|p| p.id == id) {
                playlist.name = name;
            }
        });
    }

    pub(crate) fn remove(self: Pin<&mut Self>, id: &QString) {
        let Some(id) = list_id(id) else {
            return;
        };
        session::edit_playlists(|playlists| playlists.retain(|p| p.id != id));
    }

    pub(crate) fn remove_tracks(self: Pin<&mut Self>, rows: &QList<i32>) {
        edit_shown(|playlist, positions| remove_rows(playlist, positions, rows.iter().copied()));
    }

    pub(crate) fn move_tracks(self: Pin<&mut Self>, rows: &QList<i32>, to: i32) {
        edit_shown(|playlist, positions| {
            move_rows(playlist, positions, rows.iter().copied(), to);
        });
    }

    pub(crate) fn export_playlist(&self, id: &QString, file: &QUrl) -> QString {
        let (Some(id), Some(target)) = (list_id(id), local_file(file)) else {
            return QString::default();
        };
        let playlists = session::playlists();
        let Some(playlist) = playlists.iter().find(|p| p.id == id) else {
            return QString::default();
        };
        let catalog = session::catalog();
        let missing = session::missing();
        let (entries, gone) = export_entries(playlist, catalog.as_deref(), &missing);
        let message = match lune_core::m3u::export(&target, entries) {
            Ok(unwritable) => export_message(&target, playlist.track_ids.len(), gone + unwritable),
            Err(err) => format!("Could not export “{}”: {err}", playlist.name),
        };
        QString::from(&message)
    }

    pub(crate) fn import_playlist(mut self: Pin<&mut Self>, file: &QUrl) -> QString {
        let Some(path) = local_file(file) else {
            return QString::default();
        };
        let shown = path.display();
        let listed = match lune_core::m3u::read(&path) {
            Ok(listed) => listed,
            Err(err) => return QString::from(&format!("Could not read “{shown}”: {err}")),
        };
        let catalog = session::catalog();
        let found = import_ids(&listed, catalog.as_deref(), &session::missing());
        let name = suggested_name(&imported_name(&path), &session::playlists());
        let message = match import_outcome(&shown.to_string(), &name, listed.len(), found.len()) {
            Imported::Nothing(message) => message,
            Imported::Playlist(message) => match session::create_playlist(name, found) {
                Some(id) => {
                    self.as_mut()
                        .playlist_chosen(QString::from(&id.to_string()));
                    message
                }
                None => "The playlists haven't loaded yet.".to_owned(),
            },
        };
        QString::from(&message)
    }

    pub(crate) fn suggested_name_from_qml(&self, base: &QString) -> QString {
        QString::from(&suggested_name(&base.to_string(), &self.playlists))
    }

    pub(crate) fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        list_model::data(ROLES, self.playlist(index.row()), role)
    }

    pub(crate) fn row_count(&self, parent: &QModelIndex) -> i32 {
        list_model::row_count(self.playlists.len(), parent)
    }

    pub(crate) fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        list_model::role_names(ROLES)
    }
}

/// Edits the playlist the main pane shows, given each of its rows' position
/// in the playlist.
fn edit_shown(edit: impl FnOnce(&mut Playlist, &[Option<usize>])) {
    let (Source::Playlist { id: Some(id) }, Some(catalog)) =
        (session::browse().source, session::catalog())
    else {
        return;
    };
    let view = session::view();
    session::edit_playlists(|playlists| {
        if let Some(playlist) = playlists.iter_mut().find(|p| p.id == id) {
            let positions = catalog.playlist_positions(&view, &playlist.track_ids);
            edit(playlist, &positions);
        }
    });
}

/// Removes the tracks a view of `playlist` shows at `rows`, given each of
/// its rows' position (`Catalog::playlist_positions`).
fn remove_rows(
    playlist: &mut Playlist,
    positions: &[Option<usize>],
    rows: impl IntoIterator<Item = i32>,
) {
    playlist.remove(&picked(positions, rows));
}

/// Moves the tracks a view of `playlist` shows at `rows` to before its row
/// `to`, or to the end when `to` is past the last.
fn move_rows(
    playlist: &mut Playlist,
    positions: &[Option<usize>],
    rows: impl IntoIterator<Item = i32>,
    to: i32,
) {
    let moving = picked(positions, rows);
    let to = usize::try_from(to)
        .ok()
        .and_then(|row| positions.get(row).copied().flatten())
        .unwrap_or(playlist.track_ids.len());
    playlist.move_to(&moving, to);
}

fn picked(positions: &[Option<usize>], rows: impl IntoIterator<Item = i32>) -> Vec<usize> {
    rows.into_iter()
        .filter_map(|row| usize::try_from(row).ok())
        .filter_map(|row| positions.get(row).copied().flatten())
        .collect()
}

/// `name` as a menu item shows it: as written, so `&` isn't a mnemonic
/// and markup isn't styled. A word joiner after `<` keeps it from opening
/// a tag, and shows nothing.
fn menu_text(name: &str) -> String {
    name.replace('&', "&&").replace('<', "<\u{2060}")
}

fn list_id(id: &QString) -> Option<ListId> {
    id.to_string().parse().ok()
}

/// Trimmed; `None` when that leaves nothing.
fn playlist_name(name: &QString) -> Option<String> {
    let name = name.to_string();
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

fn local_file(file: &QUrl) -> Option<PathBuf> {
    let path = file.to_local_file()?.to_string();
    if path.is_empty() {
        tracing::warn!(url = %file.to_qstring(), "not a local file");
        return None;
    }
    Some(PathBuf::from(path))
}

/// What exporting `playlist` writes, in order: each track's file, length
/// and label, missing ones included. Also how many were left out because
/// the library no longer has them.
fn export_entries<'a>(
    playlist: &Playlist,
    catalog: Option<&'a Catalog>,
    missing: &'a [MissingTrack],
) -> (Vec<m3u::Entry<'a>>, usize) {
    let missing: HashMap<i64, &MissingTrack> = missing.iter().map(|t| (t.id, t)).collect();
    let mut entries = Vec::with_capacity(playlist.track_ids.len());
    let mut gone = 0;
    for id in &playlist.track_ids {
        if let Some(track) = catalog.and_then(|c| c.by_id(*id)) {
            entries.push(m3u::Entry {
                path: &track.path,
                duration_ms: Some(track.duration_ms),
                artist: track.artist.as_deref(),
                title: &track.title,
            });
        } else if let Some(track) = missing.get(id) {
            entries.push(m3u::Entry {
                path: &track.path,
                duration_ms: None,
                artist: track.artist.as_deref(),
                title: &track.title,
            });
        } else {
            gone += 1;
        }
    }
    (entries, gone)
}

fn export_message(target: &Path, tracks: usize, left_out: usize) -> String {
    let target = target.display();
    if left_out == 0 {
        return format!("Exported {tracks} track(s) to “{target}”.");
    }
    format!(
        "Exported {} of {tracks} track(s) to “{target}”. {left_out} weren't: they have left \
         the library, or their file name can't be saved in a playlist file.",
        tracks - left_out.min(tracks)
    )
}

/// What an import does: make a playlist, or nothing, and what it tells the user.
#[derive(Debug, PartialEq, Eq)]
enum Imported {
    Nothing(String),
    Playlist(String),
}

/// What importing playlist file `file`, which lists `listed` tracks of
/// which `found` are in the library, does as playlist `name`. Nothing is made
/// when no track was found.
fn import_outcome(file: &str, name: &str, listed: usize, found: usize) -> Imported {
    if listed == 0 {
        Imported::Nothing(format!("“{file}” lists no tracks."))
    } else if found == 0 {
        Imported::Nothing(format!(
            "None of the {listed} track(s) “{file}” lists are in your library."
        ))
    } else {
        Imported::Playlist(format!(
            "Imported “{name}”: {found} of {listed} track(s) found."
        ))
    }
}

/// The library tracks, present or missing, at `paths`, in order: by the
/// path as stored, or else with links resolved, as scans store paths.
/// Paths no track has are left out.
fn import_ids(paths: &[PathBuf], catalog: Option<&Catalog>, missing: &[MissingTrack]) -> Vec<i64> {
    let present = catalog
        .into_iter()
        .flat_map(|c| (0..c.len()).filter_map(|i| c.track(i)))
        .map(|t| (t.path.as_path(), t.id));
    let by_path: HashMap<&Path, i64> = present
        .chain(missing.iter().map(|t| (t.path.as_path(), t.id)))
        .collect();
    paths
        .iter()
        .filter_map(|path| {
            by_path.get(path.as_path()).copied().or_else(|| {
                if names_another_machine(path) {
                    return None;
                }
                let resolved = std::fs::canonicalize(path).ok()?;
                by_path.get(resolved.as_path()).copied()
            })
        })
        .collect()
}

/// Whether `path` starts with two separators, as Windows network and device
/// paths do (`\\host\share`, `//host/share`, `\\?\…`, `\\.\…`). Resolving one
/// connects to that host and signs in as the user, so a playlist file from
/// anywhere could make the app send the user's credentials to a server it
/// names. Checked as text: Windows reads `//host` as a network path where
/// `Path`'s prefix parsing may not.
fn names_another_machine(path: &Path) -> bool {
    let text = path.as_os_str().to_string_lossy();
    let separator = |c: char| c == '\\' || c == '/';
    // The first character is ASCII when it is a separator, so slicing after it is safe.
    cfg!(windows) && text.starts_with(separator) && text[1..].starts_with(separator)
}

/// A playlist file's name without its extension.
fn imported_name(file: &Path) -> String {
    file.file_stem()
        .map(|stem| stem.to_string_lossy().trim().to_owned())
        .filter(|stem| !stem.is_empty())
        .unwrap_or_else(|| "Imported Playlist".to_owned())
}

fn suggested_name(base: &str, playlists: &[Playlist]) -> String {
    let taken = |name: &str| playlists.iter().any(|p| p.name == name);
    if !taken(base) {
        return base.to_owned();
    }
    (2..)
        .map(|n| format!("{base} {n}"))
        .find(|name| !taken(name))
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "../tests/models/playlists_test.rs"]
mod tests;
