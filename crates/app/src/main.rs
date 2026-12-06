// No console window behind the app in release builds on Windows; they log to
// a file instead (`logging::HAS_CONSOLE`). Debug builds keep the console for the log.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

// One module per folder, each named after it: `api/` is the QML-facing
// objects and the layers they reach, `models/` the list models behind the
// views, and `qml/` the CXX-Qt bridges and the helpers they set their
// properties with. `main.rs` is the process entry, and its own work is
// `api::startup`.
mod api;
mod config;
mod logging;
mod models;
mod qml;
#[cfg(test)]
#[path = "tests/test_util.rs"]
mod test_util;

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
