#[cfg(test)]
use std::path::PathBuf;

#[cfg(test)]
pub use engine_contracts::{BoxError, EngineError, Result};

#[cfg(test)]
#[path = "tests/error_test.rs"]
mod tests;
