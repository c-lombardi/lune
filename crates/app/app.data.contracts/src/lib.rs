//! The contract between the data layer and the features that open the
//! library on their own threads.
//!
//! The library thread opens the library first; every other connection waits
//! for it through [`Connections`], so no two connections migrate. The
//! implementation, and the Qt-bound cover models that use it, stay in the app.

mod connections;
mod opening;

pub use connections::Connections;
pub use opening::Opening;
