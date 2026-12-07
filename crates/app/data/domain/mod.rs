//! The data layer's implementation (`app.data.domain`): the connection gate,
//! cover decoding, the library thread and writer re-exports, and the OS
//! adapters. The ports they implement are in `app.data.contracts`.

pub(crate) mod connections_provider;
pub(crate) mod covers;
pub(crate) mod library;
pub(crate) mod platform;
