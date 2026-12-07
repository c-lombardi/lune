//! The app's API layer (`app.api.contracts` and `app.api.domain`): the objects
//! QML reaches through `qml.transport`, the startup entry, and the logic behind
//! them. `contract.rs` is what the rest of the app may name; `domain/` holds
//! the feature implementations.

pub(crate) mod contract;
pub(crate) mod domain;
