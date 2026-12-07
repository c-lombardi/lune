// No console window behind the app in release builds on Windows; they log to
// a file instead (`logging::HAS_CONSOLE`). Debug builds keep the console for the log.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

// Each layer is a module with a `contract.rs` (what the rest of the app may
// name, `app.<layer>.contracts`) and a `domain/` (the implementation,
// `app.<layer>.domain`): `api/`, `models/`, `data/`, and `session/`.
// `qml.transport/` is the CXX-Qt bridge contract with QML (one folder, which
// CXX-Qt requires). Its path is the dotted name, so the module it holds is
// loaded through `#[path]` as `transport`. `main.rs` is the process entry and
// calls `api::contract::run`.
mod api;
mod config;
mod data;
mod list_model;
mod logging;
mod models;
mod session;
#[cfg(test)]
#[path = "tests/test_util.rs"]
mod test_util;
#[path = "qml.transport/mod.rs"]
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
    api::contract::run(config)
}

#[cfg(test)]
#[path = "tests/package_names_test.rs"]
mod package_names_test;
#[cfg(test)]
#[path = "tests/qml_api_map_test.rs"]
mod qml_api_map_test;
#[cfg(test)]
#[path = "tests/main_test.rs"]
mod tests;
