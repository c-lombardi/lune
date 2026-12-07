//! The library's data, in `crates/app/library/data`: the thread that
//! keeps the DB in line with the folders, the one connection that writes it,
//! and the port the writer reads the queue through.

pub use data_library::{SessionSaves, library_service, writer};
