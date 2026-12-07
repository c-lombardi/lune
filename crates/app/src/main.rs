// No console window behind the app in release builds on Windows; they log to
// a file instead (`logging::HAS_CONSOLE`). Debug builds keep the console for the log.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

// One folder per consumer feature: each holds the API and/or list model that
// names it. `data/` holds the resources the features share, `session.rs` the
// state they share, and `qml/` the CXX-Qt bridges (one folder, which CXX-Qt
// requires). `main.rs` is the process entry, and its own work is
// `startup::api`.
mod album_grid;
mod albums;
mod bench;
mod columns;
mod config;
mod data;
mod filters;
mod grouping_bar;
mod left_out;
mod library;
mod list_model;
mod logging;
mod missing;
mod player;
mod playlists;
mod preferences;
mod qml;
mod queue;
mod self_test;
mod session;
mod session_provider;
mod sort_menu;
mod startup;
#[cfg(test)]
#[path = "tests/test_util.rs"]
mod test_util;
mod track_properties;
mod track_selection;
mod window_layout;

use std::time::Instant;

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
    startup::api::run(config)
}

#[cfg(test)]
#[path = "tests/qml_api_map_test.rs"]
mod qml_api_map_test;
#[cfg(test)]
#[path = "tests/main_test.rs"]
mod tests;
