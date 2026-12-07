//! The data layer's contract (`app.data.contracts`): the connections the
//! features open besides the library thread's, and the opening handle that
//! thread reports through. The gate is `app.data.domain`'s
//! `connections_provider`.

mod connections;
mod opening;

pub use connections::{Connections, open, opening};
pub use opening::Opening;
