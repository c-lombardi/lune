//! What the app needs from `lune-core`'s read-only library connections.
//!
//! The values are core's own vocabulary; the port is the part of [`Library`]
//! the app uses off the library thread. The app's `app-core` consumer opens
//! the connection and returns the port, so `src/data/connections` never names
//! the database implementation.

mod library_reader;

pub use library_reader::LibraryReader;
