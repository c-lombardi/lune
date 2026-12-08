//! What QML may name of the model layer (`qml.models.contracts`): the model
//! types the QML bridges hold. The implementations are in `app.models.domain`.
//!
//! Called by `qml` only: every bridge that holds a model names it here, and
//! nothing below `models/` does.
//!
//! This is the dotted folder beside `models/`, named for its consumer (`qml`)
//! and its producer (`models`); `models/mod.rs` re-exports it as its `contract`.

pub(crate) use crate::models::domain::album_grid::AlbumGridModelRust;
pub(crate) use crate::models::domain::albums::AlbumListModelRust;
pub(crate) use crate::models::domain::filters::FiltersRust;
pub(crate) use crate::models::domain::grouping_bar::GroupingBarRust;
pub(crate) use crate::models::domain::left_out::LeftOutModelRust;
pub(crate) use crate::models::domain::missing::MissingModelRust;
pub(crate) use crate::models::domain::playlists::PlaylistsRust;
pub(crate) use crate::models::domain::queue::QueueRust;
pub(crate) use crate::models::domain::track_properties::TrackPropertiesRust;
