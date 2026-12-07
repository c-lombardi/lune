use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub enum OutputKind {
    /// `preferred` is an [`OutputDevice::id`](crate::OutputDevice::id). Without
    /// one, or while it isn't connected, the system default plays.
    Device { preferred: Option<String> },
    /// The file must not exist yet; an existing file is never overwritten.
    Capture {
        path: Option<PathBuf>,
        rate: u32,
        channels: usize,
        /// Pace rendering in real time (like a device). When false, renders as
        /// fast as the output buffer handler can supply audio, without
        /// counting underruns.
        realtime: bool,
    },
}
