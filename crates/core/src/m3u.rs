//! M3U playlist files, as other players read and write them: one path per
//! line, each optionally after an `#EXTINF` line with its length and label.
//! Lune writes extended M3U8 (UTF-8) and reads M3U and M3U8.

use std::path::{Path, PathBuf};

use crate::{CoreError, Result};

/// The extensions a playlist file may have, so an export can never replace
/// a music file.
const EXTENSIONS: [&str; 2] = ["m3u8", "m3u"];

/// One track to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry<'a> {
    pub path: &'a Path,
    /// `None` when unknown, such as for a track whose file is missing.
    pub duration_ms: Option<u64>,
    pub artist: Option<&'a str>,
    pub title: &'a str,
}

/// The playlist file's text, and how many entries it leaves out: those
/// whose path no M3U8 reads back, as it isn't UTF-8, holds a line break, or
/// starts or ends with a space.
pub fn format<'a>(entries: impl IntoIterator<Item = Entry<'a>>) -> (String, usize) {
    let mut text = String::from("#EXTM3U\n");
    let mut skipped = 0;
    for entry in entries {
        let readable = |p: &&str| !p.contains(['\n', '\r']) && p.trim() == *p;
        let Some(path) = entry.path.to_str().filter(readable) else {
            skipped += 1;
            continue;
        };
        let seconds = entry.duration_ms.map_or(-1, |ms| {
            i64::try_from(ms.saturating_add(500) / 1000).unwrap_or(i64::MAX)
        });
        let label = match entry.artist {
            Some(artist) => format!("{artist} - {}", entry.title),
            None => entry.title.to_owned(),
        };
        let label = label.replace(['\n', '\r'], " ");
        text.push_str(&format!("#EXTINF:{seconds},{label}\n{path}\n"));
    }
    (text, skipped)
}

/// Writes `entries` to `target`, which must end in `.m3u8` or `.m3u`.
/// Returns how many were left out (see [`format`]).
pub fn export<'a>(target: &Path, entries: impl IntoIterator<Item = Entry<'a>>) -> Result<usize> {
    if !is_playlist_file(target) {
        return Err(CoreError::NotAPlaylistFile(target.to_path_buf()));
    }
    let (text, skipped) = format(entries);
    write_playlist_file(target, text.as_bytes())?;
    Ok(skipped)
}

/// Writes in place, without a temporary file beside it: in a Flatpak the
/// save dialog's portal lets the app write only the file the user chose.
#[expect(
    clippy::disallowed_methods,
    reason = "writes the .m3u8 or .m3u file the user chose, never a music file"
)]
fn write_playlist_file(target: &Path, bytes: &[u8]) -> Result<()> {
    std::fs::write(target, bytes).map_err(|source| CoreError::Io {
        path: target.to_path_buf(),
        source,
    })
}

fn is_playlist_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| EXTENSIONS.iter().any(|e| ext.eq_ignore_ascii_case(e)))
}

/// The paths the playlist file `file` lists, in order.
pub fn read(file: &Path) -> Result<Vec<PathBuf>> {
    let bytes = std::fs::read(file).map_err(|source| CoreError::Io {
        path: file.to_path_buf(),
        source,
    })?;
    Ok(parse(&bytes, file.parent().unwrap_or(Path::new(""))))
}

/// The paths a playlist file's `bytes` list, in order, with relative ones
/// under `dir`. A line that isn't UTF-8 is read as Latin-1, as older `.m3u`
/// files are; by line, so one stray byte leaves the others alone.
pub fn parse(bytes: &[u8], dir: &Path) -> Vec<PathBuf> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    let lines: Vec<String> = bytes
        .split(|&b| b == b'\n')
        .map(|line| match std::str::from_utf8(line) {
            Ok(text) => text.to_owned(),
            Err(_) => line.iter().map(|&b| char::from(b)).collect(),
        })
        .collect();
    lines
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| match line.strip_prefix("file://") {
            Some(url) => file_url_path(url),
            None => Some(PathBuf::from(line)),
        })
        .map(|path| {
            if path.is_relative() {
                dir.join(path)
            } else {
                path
            }
        })
        .collect()
}

/// The path of a `file://` URL, given what follows the scheme. `None` for
/// another host, or escapes that don't decode to UTF-8.
fn file_url_path(rest: &str) -> Option<PathBuf> {
    let path = rest.strip_prefix("localhost").unwrap_or(rest);
    if !path.starts_with('/') {
        return None;
    }
    let decoded = percent_decode(path)?;
    // `file:///C:/Music` names `C:/Music` on Windows.
    let windows_drive = decoded.len() > 2
        && decoded.as_bytes()[1].is_ascii_alphabetic()
        && decoded.as_bytes()[2] == b':';
    if cfg!(windows) && windows_drive {
        return Some(PathBuf::from(&decoded[1..]));
    }
    Some(PathBuf::from(decoded))
}

fn percent_decode(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&byte, tail)) = rest.split_first() {
        if byte == b'%'
            && let Some(hex) = tail
                .get(..2)
                .filter(|hex| hex.iter().all(u8::is_ascii_hexdigit))
            && let Some(value) = std::str::from_utf8(hex)
                .ok()
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
        {
            bytes.push(value);
            rest = &tail[2..];
        } else {
            bytes.push(byte);
            rest = tail;
        }
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
#[path = "tests/m3u_test.rs"]
mod tests;
