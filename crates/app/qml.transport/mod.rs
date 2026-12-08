//! Rust's bridges to Qt, one per file: every object QML can use, with its
//! properties, signals, and invokable methods, and the C++ helpers Rust calls.
//! [`contract`] is the one surface the views and the rest of the app name; it
//! lives in the dotted folder beside this one, `qml.transport.contracts`, and
//! is re-exported here so callers reach it through the layer. The bridges are
//! crate-visible so it can re-export them.
//! The code behind each is in `api.contracts/` and `api/domain/`,
//! `qml.models.contracts/` and `models/domain/`, or [`crate::data::domain::platform`]
//! (the OS adapters).
//! CXX-Qt needs every bridge of a QML module in one
//! folder (QTBUG-93443), which is why they are kept apart from their code.

pub(crate) use crate::transport_contracts as contract;

pub(crate) mod album_grid;
pub(crate) mod albums;
pub(crate) mod bench;
pub(crate) mod clipboard;
pub(crate) mod color_scheme;
pub(crate) mod columns;
pub(crate) mod desktop_entry;
pub(crate) mod filters;
pub(crate) mod grouping_bar;
pub(crate) mod left_out;
pub(crate) mod library;
pub(crate) mod list_model;
pub(crate) mod logging;
pub(crate) mod missing;
pub(crate) mod player;
pub(crate) mod playlists;
pub(crate) mod preferences;
pub(crate) mod property;
pub(crate) mod queue;
pub(crate) mod self_test;
pub(crate) mod single_instance;
pub(crate) mod track_properties;
pub(crate) mod track_selection;
pub(crate) mod window_layout;
