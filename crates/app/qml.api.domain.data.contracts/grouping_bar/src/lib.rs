//! The GroupingBar's data contract: the port the API saves and restores the
//! chosen source through.
//!
//! The port deals in domain selections only; where and how they are stored
//! is the implementation's business.

pub mod grouping_store;
pub mod store_error;

pub use grouping_store::GroupingStore;
pub use store_error::StoreError;
