//! What startup gives the app (`fn main`) and what it needs back: the paths
//! one launch works from, the ports for the effects it makes, and the outcome
//! it reaches.
//!
//! No QML file uses it: it is the slice behind the process entry point, not
//! an object QML creates.
//!
//! One type (or trait) per file, re-exported here.

pub mod library_lock;
pub mod lock_error;
pub mod outcome;
pub mod preparation;
pub mod second_instance;
pub mod shutdown;
pub mod startup_api;
pub mod startup_error;
pub mod startup_paths;
pub mod ui;

pub use library_lock::LibraryLock;
pub use lock_error::LockError;
pub use outcome::Outcome;
pub use preparation::Preparation;
pub use second_instance::SecondInstance;
pub use shutdown::Shutdown;
pub use startup_api::StartupApi;
pub use startup_error::StartupError;
pub use startup_paths::StartupPaths;
pub use ui::Ui;
