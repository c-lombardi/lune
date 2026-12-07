//! The API layer's implementation (`app.api.domain`): one module per feature,
//! each the composition root for its QML object. The surface the rest of the
//! app names is `app.api.contracts`.

pub(crate) mod bench;
pub(crate) mod columns;
pub(crate) mod grouping_bar;
pub(crate) mod library;
pub(crate) mod player;
pub(crate) mod preferences;
pub(crate) mod queue;
pub(crate) mod self_test;
pub(crate) mod startup;
pub(crate) mod track_selection;
pub(crate) mod window_layout;
