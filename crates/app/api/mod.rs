//! The app's API layer (`app.api.contracts` and `app.api.domain`): the objects
//! QML reaches through `qml.transport`, the startup entry, and the logic behind
//! them. `api.contracts/` beside this folder is what the rest of the app may
//! name, re-exported here as [`contract`]; `domain/` holds the feature
//! implementations.

pub(crate) use crate::api_contracts as contract;
pub(crate) mod domain;
