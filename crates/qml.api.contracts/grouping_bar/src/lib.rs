//! The GroupingBar API's contract: exactly what the QML bridge may read and
//! call.
//!
//! The bridge depends on this crate, not on the API implementation, so the
//! API can be replaced without touching the Qt layer. The values are plain
//! Rust; the bridge turns them into QObjects and `QVariant`s.
//!
//! One type (or trait) per file, re-exported here.

pub mod api_error;
pub mod chosen;
pub mod grouping_bar_api;
pub mod grouping_bar_tab;
pub mod grouping_bar_view;

pub use api_error::ApiError;
pub use chosen::Chosen;
pub use grouping_bar_api::GroupingBarApi;
pub use grouping_bar_tab::GroupingBarTab;
pub use grouping_bar_view::GroupingBarView;
