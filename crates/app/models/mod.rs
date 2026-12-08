//! The app's list models (`qml.models.contracts` and `app.models.domain`): the
//! rows QML shows through `qml.transport`. `qml.models.contracts/` beside this
//! folder names the model types the bridges hold, re-exported here as
//! [`contract`]; `domain/` holds their logic.

pub(crate) use crate::models_contracts as contract;
pub(crate) mod domain;
