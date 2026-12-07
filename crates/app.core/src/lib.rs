//! The app's side of the `lune-core` boundary.
//!
//! The app uses core's value types as its vocabulary; this crate is the only
//! app crate that names the concrete library connection. It opens the
//! read-only connection and returns [`LibraryReader`], so callers never hold a
//! database handle.

mod open_library;

use std::path::Path;

pub use app_core_contracts::LibraryReader;
pub use lune_core::*;
pub use open_library::OpenLibrary;

/// Opens the library read-only for a worker, or explains why it couldn't.
pub fn open_read_only(path: &Path) -> lune_core::Result<Box<dyn LibraryReader>> {
    Library::open_read_only(path)
        .map(|library| Box::new(OpenLibrary::new(library)) as Box<dyn LibraryReader>)
}
