//! The GroupingBar domain's contract: the model the business rules work in,
//! and the port the API calls them through.
//!
//! Nothing here knows about QML, Qt, the library database, or the session.
//! The domain implementation ([`domain_grouping_bar`]) owns the rules about
//! which tabs there are and what choosing one means; the API depends on
//! [`GroupingDomain`], never on the implementation.
//!
//! One type (or trait) per file, re-exported here.

pub mod choose_error;
pub mod grouping;
pub mod grouping_domain;
pub mod grouping_listener;
pub mod selection;
pub mod tab;
pub mod tab_kind;

pub use choose_error::ChooseError;
pub use grouping::Grouping;
pub use grouping_domain::GroupingDomain;
pub use grouping_listener::GroupingListener;
pub use selection::Selection;
pub use tab::Tab;
pub use tab_kind::TabKind;
