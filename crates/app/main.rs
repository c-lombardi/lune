// No console window behind the app in release builds on Windows; they log to
// a file instead (`logging::HAS_CONSOLE`). Debug builds keep the console for the log.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

// Each layer has a `domain/` (the implementation, `app.<layer>.domain`) and a
// contract in the dotted folder beside it, named for the consumer that calls it
// (what that consumer may name): `api.contracts/`, `session.contracts/`, and
// `data.contracts/`, which several layers call and so the app root names
// (`app.<layer>.contracts`), and `qml.models.contracts/`, which only QML calls.
// `qml.transport/` holds the CXX-Qt bridges with QML (one folder, which CXX-Qt
// requires) and `qml.transport.contracts/` is its contract. Dotted names are no
// identifiers, so every dotted folder is loaded through `#[path]`, and each
// layer re-exports its own contract as `contract` for its callers. `main.rs` is
// the process entry and calls `api::contract::run`.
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
#[path = "api.contracts/mod.rs"]
mod api_contracts;
#[path = "data.contracts/mod.rs"]
mod data_contracts;
#[path = "qml.models.contracts/mod.rs"]
mod models_contracts;
#[path = "session.contracts/mod.rs"]
mod session_contracts;
#[path = "qml.transport/mod.rs"]
mod transport;
#[path = "qml.transport.contracts/mod.rs"]
mod transport_contracts;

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
#[path = "tests/architecture_test.rs"]
mod architecture_test;
#[cfg(test)]
#[path = "tests/package_names_test.rs"]
mod package_names_test;
#[cfg(test)]
#[path = "tests/qml_api_map_test.rs"]
mod qml_api_map_test;
#[cfg(test)]
#[path = "tests/main_test.rs"]
mod tests;
