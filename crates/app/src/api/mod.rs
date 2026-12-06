//! The objects QML uses directly: their properties, signals, and invokable
//! methods, and the layers they reach, each folder named by its access path.
//! [`domain`] holds the rules and, under it, the state the objects share
//! ([`domain::session`]) and the resources behind it ([`domain::data`]).
//!
//! Which views use which object — and the bridge that exposes each object — is
//! one table in `crates/app/qml/README.md`, kept true by
//! `src/tests/qml_api_map_test.rs`. This list is the other direction, module
//! to object, one module per object, with its contract in the crate named
//! after it (`crates/app/qml.api.contracts/<object>`):
//!
//! - `columns` → `Columns`: the composition root for the Columns slice
//! - `library` → `Library`: still holds its rules here; only its contracts
//!   are sliced
//! - `player` → `Player`: the composition root for its slice, and the port
//!   adapters over the session state and the audio output
//! - `preferences` → `Preferences`: still holds its rules here; only its
//!   contracts are sliced
//! - `track_selection` → `TrackSelection`: the composition root for its slice
//! - `window_layout` → `WindowLayout`: the composition root for its slice
//! - `grouping_bar` → `GroupingBar`: the composition root for its slice,
//!   and the adapter between its groupings and `lune-core`'s
//! - `queue` → `Queue`: the composition root for its slice
//! - `bench` → `BenchProbe`
//! - `self_test` → `SelfTest`: `--self-test`'s checks and exit code
//! - `startup` → no QML object: the slice behind `fn main` (one launch: take
//!   the library, hand off to a running instance, wire the app, run Qt, then
//!   save). `main.rs` calls it and does nothing else.
//!
//! A sliced feature's module is its composition root into
//! `crates/app/qml.api/<feature>`, which orchestrates
//! `crates/app/qml.api.domain` and the session and data layers beneath it
//! (`crates/app/qml.api.domain.session`, `crates/app/qml.api.domain.data`)
//! for that feature. The rest still hold their orchestration here until they
//! are sliced.

pub mod bench;
pub mod columns;
pub mod domain;
pub mod grouping_bar;
pub mod library;
pub mod player;
pub mod preferences;
pub mod queue;
pub mod self_test;
pub mod startup;
pub mod track_selection;
pub mod window_layout;
