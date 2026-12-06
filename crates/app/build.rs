use std::path::{Path, PathBuf};

use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

/// Every file under `dir`, subdirectories included, joined with `/` on
/// every platform: cxx-qt writes these paths into the qmldir as given, and a
/// `\` there gives each QML file a URL that `qrc:` paths don't resolve
/// against.
///
/// The walk is recursive because the QML files are grouped by role in
/// subdirectories (`panes/`, `dialogs/`, …): a walker that only read the top
/// level would drop every view in them without saying so.
fn files(dir: &str, extension: &str) -> std::io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut directories = vec![dir.to_owned()];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(&directory)? {
            let entry = entry?;
            let name = PathBuf::from(entry.file_name());
            let path = format!("{directory}/{}", name.display());
            if entry.file_type()?.is_dir() {
                directories.push(path);
            } else if name.extension().is_some_and(|ext| ext == extension) {
                files.push(PathBuf::from(path));
            }
        }
    }
    files.sort();
    Ok(files)
}

#[expect(
    unsafe_code,
    reason = "cc_builder is unsafe because it exposes cxx-qt's cc::Build"
)]
fn main() -> std::io::Result<()> {
    // Every QML file and icon in `qml/` is built in, so a new one can't be left out.
    println!("cargo::rerun-if-changed=qml");
    println!("cargo::rerun-if-changed=../../packaging/icon/lune-1024.png");
    const SINGLETONS: [&str; 1] = ["qml/Theme.qml"];
    let is_singleton = |path: &Path| SINGLETONS.iter().any(|singleton| path.ends_with(singleton));
    let components: Vec<PathBuf> = files("qml", "qml")?
        .into_iter()
        .filter(|path| !is_singleton(path))
        .collect();
    // The Rust models derive from QAbstractListModel, which QtQml exports.
    // Without this, qmlls can't resolve their base type or the models.
    let module = QmlModule::new("com.lune.player")
        .depend("QtQml")
        .qml_files(components)
        .qml_files(SINGLETONS.map(|path| QmlFile::from(path).singleton(true)));
    let builder = CxxQtBuilder::new_qml_module(module);
    // qmlcachegen writes QML string literals into C++ as UTF-8, which MSVC
    // otherwise reads in the system code page, turning "·" into "Â·".
    let builder = if std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "msvc") {
        unsafe {
            builder.cc_builder(|cc| {
                cc.flag("/utf-8");
            })
        }
    } else {
        builder
    };
    builder
        .files([
            "src/qml/album_grid.rs",
            "src/qml/albums.rs",
            "src/qml/bench.rs",
            "src/qml/clipboard.rs",
            "src/qml/color_scheme.rs",
            "src/qml/columns.rs",
            "src/qml/desktop_entry.rs",
            "src/qml/filters.rs",
            "src/qml/grouping_bar.rs",
            "src/qml/left_out.rs",
            "src/qml/library.rs",
            "src/qml/list_model.rs",
            "src/qml/logging.rs",
            "src/qml/missing.rs",
            "src/qml/player.rs",
            "src/qml/playlists.rs",
            "src/qml/preferences.rs",
            "src/qml/self_test.rs",
            "src/qml/track_properties.rs",
            "src/qml/queue.rs",
            "src/qml/single_instance.rs",
            "src/qml/track_selection.rs",
            "src/qml/window_layout.rs",
        ])
        .qrc_resources(files("qml/icons", "svg")?)
        // The app icon stays in packaging/, where the bundles take it from.
        .qrc("icon.qrc")
        .qt_module("Quick")
        .qt_module("Network")
        .build();
    println!("cargo::rerun-if-changed=../../packaging/windows/lune.rc");
    println!("cargo::rerun-if-changed=../../packaging/windows/lune.ico");
    embed_resource::compile("../../packaging/windows/lune.rc", embed_resource::NONE)
        .manifest_required()
        .map_err(std::io::Error::other)?;
    Ok(())
}
