//! The data layer's contract (`app.data.contracts`): the connections the
//! features open besides the library thread's, and the opening handle that
//! thread reports through. The gate is `app.data.domain`'s
//! `connections_provider`.
//!
//! This is the dotted folder beside `data/`, named for the access path;
//! `data/mod.rs` re-exports it as its `contract`.

mod connections;
mod opening;

pub use connections::{Connections, open, opening};
pub use opening::Opening;
