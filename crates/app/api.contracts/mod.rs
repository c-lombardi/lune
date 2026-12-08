//! What the rest of the app may name of the API layer (`app.api.contracts`):
//! the payloads the QML bridges hold, the grouping-bar and queue surfaces the
//! models call, and the startup entry. The implementations are in
//! `app.api.domain`.
//!
//! Called by `app` (`main.rs` calls `run`), by `models` (the `grouping_bar` and
//! `queue` surfaces), and by `qml` through the payloads the bridges hold.
//!
//! This is the dotted folder beside `api/`, named for the access path; `api/mod.rs`
//! re-exports it as its `contract`.

pub(crate) use crate::api::domain::bench::BenchProbeRust;
pub(crate) use crate::api::domain::columns::ColumnsRust;
pub(crate) use crate::api::domain::library::LibraryRust;
pub(crate) use crate::api::domain::player::PlayerRust;
pub(crate) use crate::api::domain::preferences::PreferencesRust;
pub(crate) use crate::api::domain::self_test::SelfTestRust;
pub(crate) use crate::api::domain::startup::run;
pub(crate) use crate::api::domain::track_selection::TrackSelectionRust;
pub(crate) use crate::api::domain::window_layout::WindowLayoutRust;
pub(crate) use crate::api::domain::{grouping_bar, queue};
