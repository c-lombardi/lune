use std::path::PathBuf;
use std::time::Instant;

/// What a folder's probes found. Only probes read the folder, each on a
/// thread of its own, as a call into a network share that stopped answering
/// can block for good.
#[derive(Default)]
pub(crate) struct Reach {
    pub(crate) probing: Option<(u64, Instant)>,
    /// When the last probe answered, and whether it found the folder.
    pub(crate) answered: Option<(Instant, bool)>,
    /// Where the folder's links led when a probe last found it.
    pub(crate) resolved: Option<PathBuf>,
}
