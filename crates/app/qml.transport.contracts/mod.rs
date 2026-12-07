//! The contract between the transport layer and QML: every object the views
//! can name is a bridge in this module, with the properties, signals, and
//! invokables it declares. QML has no other way into the app, so this is the
//! whole surface the views and the transport layer share; the code behind each
//! bridge stays in `api/`, `models/`, and `data/`, reached from the bridges.
//!
//! This folder is `qml.transport.contracts`, the contract of the layer beside
//! it: it is named with dots like the contract crates, but it is a module of
//! the app, not a crate, and `main.rs` loads it through `#[path]` because a
//! dotted name is no identifier. A crate here cannot work: the bridges and the
//! code behind them hold each other's types, and CXX-Qt needs a QML module's
//! bridges in one folder registered by `crates/app/build.rs`, so a second crate
//! would either make a cycle or split that one registration. The bridges
//! therefore stay in `qml.transport/`; this module is only their surface.
//! `qml.transport/mod.rs` re-exports it as its `contract`, so the rest of the
//! app says `crate::transport::contract::…` as it would for any layer.
//!
//! The bridges are re-exported here so the views' access path is this one
//! contract module, the same way the rest of the app reaches the layers
//! through their `contract` module; nothing outside `transport` names a bridge
//! file directly. [`set`] is the transport side of the objects' properties:
//! the code behind a bridge updates the property the contract declares
//! through it, so that code names this module too, not `property.rs`.

pub(crate) use crate::transport::{
    album_grid, albums, bench, clipboard, color_scheme, columns, desktop_entry, filters,
    grouping_bar, left_out, library, list_model, logging, missing, player, playlists, preferences,
    queue, self_test, single_instance, track_properties, track_selection, window_layout,
};
pub(crate) use crate::transport::property::set;
