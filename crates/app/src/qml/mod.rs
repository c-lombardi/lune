//! Rust's bridges to Qt, one per file: every object QML can use, with its
//! properties, signals, and invokable methods, and the C++ helpers Rust calls.
//! The code behind each is in [`crate::api`], [`crate::models`], or
//! [`crate::platform`]. CXX-Qt needs every bridge of a QML module in one
//! folder (QTBUG-93443), which is why they are kept apart from their code.

pub mod album_grid;
pub mod albums;
pub mod bench;
pub mod clipboard;
pub mod color_scheme;
pub mod columns;
pub mod desktop_entry;
pub mod filters;
pub mod left_out;
pub mod library;
pub mod list_model;
pub mod logging;
pub mod missing;
pub mod player;
pub mod playlists;
pub mod preferences;
pub mod properties;
pub mod queue;
pub mod single_instance;
pub mod sources;
pub mod track_selection;
pub mod window_layout;
