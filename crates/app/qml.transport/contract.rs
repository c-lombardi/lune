//! The contract between the transport layer and QML: every object the views
//! can name is a bridge in this module, with the properties, signals, and
//! invokables it declares. QML has no other way into the app, so this is the
//! whole surface the views and the transport layer share; the code behind each
//! bridge stays in `api/`, `models/`, and `data/`, reached from the bridges.
//!
//! The bridges are re-exported here so the views' access path is this one
//! contract module, the same way the rest of the app reaches the layers
//! through their `contract.rs`; nothing outside `transport` names a bridge
//! file directly. [`set`] is the transport side of the objects' properties:
//! the code behind a bridge updates the property the contract declares
//! through it, so that code names this module too, not `property.rs`.

pub(crate) use super::{
    album_grid, albums, bench, clipboard, color_scheme, columns, desktop_entry, filters,
    grouping_bar, left_out, library, list_model, logging, missing, player, playlists, preferences,
    queue, self_test, single_instance, track_properties, track_selection, window_layout,
};
pub(crate) use super::property::set;
