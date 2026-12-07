// No console window behind the app in release builds on Windows; they log to
// a file instead (`logging::HAS_CONSOLE`). Debug builds keep the console for the log.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

// One folder per consumer feature: each holds the API and/or list model that
// names it. `data/` holds the resources the features share, `session.rs` the
// state they share, `transport/` the CXX-Qt bridges (one folder, which CXX-Qt
// requires), and `qml/` the views. `main.rs` is the process entry, and its own
// work is `api::startup::api`.
mod api;
mod config;
mod data;
mod list_model;
mod logging;
mod models;
mod session;
mod sort_menu;
#[cfg(test)]
#[path = "tests/test_util.rs"]
mod test_util;
mod transport;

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
    api::startup::run(config)
}

#[cfg(test)]
#[path = "tests/qml_api_map_test.rs"]
mod qml_api_map_test;
#[cfg(test)]
#[path = "tests/main_test.rs"]
mod tests;
