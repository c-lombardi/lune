// No console window behind the app in release builds on Windows; they log to
// a file instead (`logging::HAS_CONSOLE`). Debug builds keep the console for the log.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod album_grid_model;
mod album_model;
mod bench;
mod clipboard;
mod columns;
mod config;
mod connections;
mod covers;
mod desktop_entry;
mod file_manager;
mod filter_model;
mod format;
mod left_out_model;
mod library_manager;
mod library_service;
mod list_model;
mod logging;
mod media_controls;
mod missing_model;
mod player;
mod playlists_model;
mod preferences;
mod properties_model;
mod property;
mod queue_model;
mod selection;
mod session;
mod single_instance;
mod sort_menu;
mod sources_model;
#[cfg(test)]
#[path = "tests/test_util.rs"]
mod test_util;
mod ticker;
mod track_selection;
mod uri;
mod window_layout;
mod writer;

use std::time::Instant;

use anyhow::bail;
use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

/// Locations inside the QML module compiled by `build.rs`.
const MAIN_QML: &str = "qrc:/qt/qml/com/lune/player/qml/main.qml";

pub use config::config;

fn main() -> anyhow::Result<()> {
    let started = Instant::now();
    logging::init();
    run(started).inspect_err(|err| {
        // With a console, returning the error prints it.
        if !logging::HAS_CONSOLE {
            tracing::error!("{err:#}");
        }
    })
}

fn run(started: Instant) -> anyhow::Result<()> {
    let config = config::from_command_line(started)?;
    // Held until the app quits.
    let _lock = match lune_core::lock_library(&config.db_path) {
        Ok(lock) => lock,
        Err(lune_core::CoreError::LibraryInUse(_)) => {
            if single_instance::bring_running_forward(
                &config.instance_address,
                &config.activation_token,
            ) {
                tracing::warn!("another Lune has the library open; brought its window forward");
            } else {
                tracing::warn!("another Lune has the library open but didn't answer; quitting");
            }
            return Ok(());
        }
        Err(err) => bail!("couldn't lock the library: {err}"),
    };
    config::set(config)?;
    #[cfg(target_os = "linux")]
    lune_pulse_cookie::ensure();

    let mut app = QGuiApplication::new();
    let Some(app_ref) = app.as_mut() else {
        anyhow::bail!("failed to create the Qt application");
    };
    app_ref.set_application_version(&QString::from(env!("CARGO_PKG_VERSION")));
    // Fusion everywhere, so the app looks and behaves the same on every
    // platform and follows the system palette, dark mode included. The
    // platform styles don't: KDE's can't load the icons in our QML module and
    // runs menu shortcuts into their text, Windows' draw their own light or
    // dark controls under the app's palette-tinted text and backgrounds, and
    // macOS's can't be restyled. This takes precedence over Qt's
    // QT_QUICK_CONTROLS_STYLE.
    cxx_qt_lib::QQuickStyle::set_style(&QString::from("Fusion"));
    desktop_entry::register();
    let mut engine = QQmlApplicationEngine::new();

    let Some(mut engine_ref) = engine.as_mut() else {
        anyhow::bail!("failed to create the QML engine");
    };
    engine_ref
        .as_mut()
        .on_object_creation_failed(|_, url| {
            tracing::error!("failed to load QML: {url}");
            std::process::exit(1);
        })
        .release();
    engine_ref.load(&QUrl::from(MAIN_QML));
    single_instance::listen(&crate::config().instance_address);

    let Some(app_ref) = app.as_mut() else {
        anyhow::bail!("failed to create the Qt application");
    };
    let code = app_ref.exec();
    // Before the library loads, the queue in memory is empty, not the saved one.
    if session::catalog().is_some() {
        session::save(session::Save::Cursor);
    }
    session::finish_saving();
    if code != 0 {
        anyhow::bail!("Qt event loop exited with code {code}");
    }
    Ok(())
}

#[cfg(test)]
#[path = "tests/main_test.rs"]
mod tests;
