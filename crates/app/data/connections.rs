//! The library connections the features open besides the library thread's.
//! They call this contract; the gate lives in the private
//! `connections_provider`.

pub use app_data_contracts::{Connections, Opening};

use app_core::LibraryReader;

fn current() -> &'static dyn Connections {
    super::connections_provider::current()
}

pub fn open(unavailable: &str) -> Option<Box<dyn LibraryReader>> {
    current().open(unavailable)
}

pub fn opening() -> Box<dyn Opening> {
    current().opening()
}
