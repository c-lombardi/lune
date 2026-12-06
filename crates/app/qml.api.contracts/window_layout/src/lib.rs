//! What the `WindowLayout` API gives the QML bridge: the layout `main.qml`,
//! `ColumnsMenu.qml`, and `TrackPane.qml` read, and the calls they make on it.
//!
//! [`WindowLayoutView`] lives in [`window_layout_view`], [`WindowSizes`] in
//! [`window_sizes`], and [`WindowLayoutApi`] in [`window_layout_api`].
//!
//! One type (or trait) per file, re-exported here.

pub mod window_layout_api;
pub mod window_layout_view;
pub mod window_sizes;

pub use window_layout_api::WindowLayoutApi;
pub use window_layout_view::WindowLayoutView;
pub use window_sizes::WindowSizes;
