//! The library's data, in `crates/app/qml.api.domain.data/library`: the thread that
//! keeps the DB in line with the folders, the one connection that writes it,
//! and the port the writer reads the queue through.

pub use domain_data_library::{SessionSaves, library_service, writer};
