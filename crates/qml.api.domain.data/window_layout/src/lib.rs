//! The window layout's stored state.
//!
//! [`FileWindowStore`] is the only implementation; the API depends on
//! `domain-data-window-layout-contracts::WindowStore`, so it can be swapped
//! or faked.

pub mod file_window_store;

pub use file_window_store::FileWindowStore;
