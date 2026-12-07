//! What the `Columns` API gives the QML bridge: the table `Columns.qml` and
//! its menu read, as plain Rust values.
//!
//! [`ColumnView`] lives in [`column_view`]; [`ColumnsApi`] in [`columns_api`].
//!
//! One type (or trait) per file, re-exported here.

pub mod column_view;
pub mod columns_api;

pub use column_view::ColumnView;
pub use columns_api::ColumnsApi;
