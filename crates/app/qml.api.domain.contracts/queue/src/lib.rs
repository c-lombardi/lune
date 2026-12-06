//! The Queue domain's contract: the model the business rules work in, and
//! the port the API calls them through.
//!
//! Nothing here knows about QML, Qt, the library database, the session, or
//! the player. The domain implementation ([`domain_queue`]) owns the rules
//! about what the queue shows: which row is which kind, and what the totals
//! are. The API depends on [`QueueDomain`], never on the implementation.
//!
//! One type (or trait) per file, re-exported here.

pub mod missing_queued_track;
pub mod queue_domain;
pub mod queue_row;
pub mod queue_snapshot;
pub mod queue_view;
pub mod queued_track;
pub mod row_state;

pub use missing_queued_track::MissingQueuedTrack;
pub use queue_domain::QueueDomain;
pub use queue_row::QueueRow;
pub use queue_snapshot::QueueSnapshot;
pub use queue_view::QueueView;
pub use queued_track::QueuedTrack;
pub use row_state::RowState;
