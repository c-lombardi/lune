use lune_core::WindowState;

use crate::StoreError;

/// Where the window layout is kept between runs.
///
/// Only writing it is this layer's: the app restores the state as it starts,
/// with its own fallbacks, and hands it to the rules.
pub trait WindowStore: Send + Sync {
    /// Writes `state` where the layout is kept.
    fn save(&self, state: &WindowState) -> Result<(), StoreError>;
}
