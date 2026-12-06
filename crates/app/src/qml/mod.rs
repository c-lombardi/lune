//! Rust's bridges to Qt, one per file: every object QML can use, with its
//! properties, signals, and invokable methods, and the C++ helpers Rust calls.
//! The code behind each is in [`crate::api`] (the objects), [`crate::models`]
//! (the list models), or [`crate::api::domain::data::platform`] (the OS adapters).
//! CXX-Qt needs every bridge of a QML module in one
//! folder (QTBUG-93443), which is why they are kept apart from their code.

pub mod album_grid;
pub mod albums;
pub mod bench;
pub mod clipboard;
pub mod color_scheme;
pub mod columns;
pub mod desktop_entry;
pub mod filters;
pub mod grouping_bar;
pub mod left_out;
pub mod library;
pub mod list_model;
pub mod logging;
pub mod missing;
pub mod player;
pub mod playlists;
pub mod preferences;
pub(crate) mod property;
pub mod queue;
pub mod self_test;
pub mod single_instance;
pub mod track_properties;
pub mod track_selection;
pub mod window_layout;
