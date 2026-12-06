//! What the window layout's data gives its caller: [`WindowStore`] keeps the
//! state where the app put it, and [`StoreError`] says why it couldn't.
//!
//! One type (or trait) per file, re-exported here.

pub mod store_error;
pub mod window_store;

pub use store_error::StoreError;
pub use window_store::WindowStore;
